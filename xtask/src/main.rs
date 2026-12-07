// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! `cargo xtask generate --spec <fixed openapi.json> [--only a,b] [--jobs N]`
//!
//! Splits the spec into the areas in `spec/areas.toml`, tries every operation
//! on its own (drops what progenitor cannot take, with the reason), and
//! generates one client per area into `src/generated/<area>.rs`, with its
//! report in `spec/report/<area>.json`. Then, from the reports on disk, it
//! writes `spec/dropped.md`, `spec/coverage.md`, `src/generated/mod.rs`
//! and the area features in `Cargo.toml`. `--only` regenerates just those
//! areas; `--jobs` caps the threads (default 2: the generator is memory
//! hungry).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use progenitor::{GenerationSettings, Generator, InterfaceStyle};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

const STACK: usize = 512 << 20;
const METHODS: [&str; 7] = ["get", "put", "post", "delete", "patch", "head", "options"];
const HEADER: &str = "// Copyright 2026 Machani Group\n// SPDX-License-Identifier: Apache-2.0\n";

#[derive(Deserialize)]
struct Areas {
    area: Vec<AreaDef>,
}

#[derive(Deserialize)]
struct AreaDef {
    name: String,
    generate: bool,
    paths: Vec<String>,
}

struct Op {
    path: String,
    method: String,
    id: String,
}

#[derive(Serialize, Deserialize)]
struct Report {
    operations: usize,
    generated: usize,
    dropped: Vec<Dropped>,
}

#[derive(Serialize, Deserialize)]
struct Dropped {
    id: String,
    method: String,
    path: String,
    reason: String,
}

struct Args {
    spec: PathBuf,
    only: Option<Vec<String>>,
    jobs: usize,
}

fn parse_args() -> Result<Args, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("generate") {
        return Err(
            "usage: cargo xtask generate --spec <fixed openapi.json> [--only a,b] [--jobs N]"
                .into(),
        );
    }
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    Ok(Args {
        spec: value("--spec").ok_or("--spec is required")?.into(),
        only: value("--only").map(|s| s.split(',').map(str::to_string).collect()),
        jobs: value("--jobs")
            .map_or(Ok(2), |j| j.parse().map_err(|_| "--jobs takes a number"))?
            .max(1),
    })
}

fn main() -> ExitCode {
    match parse_args().and_then(|a| generate(&a)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn io<T>(r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

fn generate(args: &Args) -> Result<(), String> {
    let root = root();
    let areas: Areas = toml::from_str(&io(std::fs::read_to_string(root.join("spec/areas.toml")))?)
        .map_err(|e| e.to_string())?;
    if let Some(only) = &args.only {
        for name in only {
            if !areas.area.iter().any(|a| &a.name == name) {
                return Err(format!("no area named {name} in spec/areas.toml"));
            }
        }
    }
    let spec: Value =
        serde_json::from_slice(&io(std::fs::read(&args.spec))?).map_err(|e| e.to_string())?;
    let param = Regex::new(r"\{[^}]*\}").unwrap();
    let rules: Vec<(usize, Regex)> = areas
        .area
        .iter()
        .enumerate()
        .flat_map(|(i, a)| {
            a.paths.iter().map(move |p| {
                (
                    i,
                    Regex::new(&p.replace("{}", r"\{\}")).expect("area pattern"),
                )
            })
        })
        .collect();

    // Every operation, by area (None: no area).
    let mut by_area: BTreeMap<Option<usize>, Vec<Op>> = BTreeMap::new();
    let mut total = 0usize;
    let paths = spec["paths"].as_object().ok_or("spec has no paths")?;
    for (path, item) in paths {
        let norm = param.replace_all(path, "{}");
        let area = rules
            .iter()
            .find(|(_, re)| re.is_match(&norm))
            .map(|(i, _)| *i);
        for m in METHODS {
            if let Some(op) = item.get(m) {
                total += 1;
                let id = op["operationId"].as_str().unwrap_or("").to_string();
                by_area.entry(area).or_default().push(Op {
                    path: path.clone(),
                    method: m.into(),
                    id,
                });
            }
        }
    }

    let out_dir = root.join("src/generated");
    let report_dir = root.join("spec/report");
    io(std::fs::create_dir_all(&out_dir))?;
    io(std::fs::create_dir_all(&report_dir))?;
    let empty_enum = Regex::new(r"pub enum (\w+) \{\}").unwrap();
    let empty_ops = Vec::new();

    for (i, def) in areas.area.iter().enumerate() {
        let wanted = args.only.as_ref().is_none_or(|o| o.contains(&def.name));
        if !def.generate || !wanted {
            continue;
        }
        let ops = by_area.get(&Some(i)).unwrap_or(&empty_ops);
        let started = std::time::Instant::now();
        eprintln!("{}: {} operations", def.name, ops.len());
        // Try each operation alone, on at most `jobs` threads.
        let mut results: Vec<(usize, Result<(), String>)> = std::thread::scope(|s| {
            let mut chunks: Vec<Vec<(usize, &Op)>> = vec![Vec::new(); args.jobs];
            for (k, op) in ops.iter().enumerate() {
                chunks[k % args.jobs].push((k, op));
            }
            let handles: Vec<_> = chunks
                .into_iter()
                .map(|chunk| {
                    let spec = &spec;
                    // typify recurses deeply on some schemas: a large stack.
                    std::thread::Builder::new()
                        .stack_size(STACK)
                        .spawn_scoped(s, move || {
                            chunk
                                .into_iter()
                                .map(|(k, op)| {
                                    (k, try_generate(&sub_spec(spec, &[op])).map(|_| ()))
                                })
                                .collect::<Vec<_>>()
                        })
                        .expect("spawn")
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        results.sort_by_key(|(k, _)| *k);
        let mut ok: Vec<&Op> = Vec::new();
        let mut bad: Vec<(&Op, String)> = Vec::new();
        for (k, r) in results {
            match r {
                Ok(()) => ok.push(&ops[k]),
                Err(e) => bad.push((&ops[k], e)),
            }
        }
        eprintln!("  {} pass alone ({:.0?})", ok.len(), started.elapsed());
        // Then the area as a whole; an operation that only fails in company
        // (a duplicate name, say) is found by its id in the error and dropped.
        let code = loop {
            let area_spec = sub_spec(&spec, &ok);
            let attempt = std::thread::scope(|s| {
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(s, || try_generate(&area_spec))
                    .expect("spawn")
                    .join()
                    .unwrap()
            });
            match attempt {
                Ok(code) => break code,
                Err(e) => match ok
                    .iter()
                    .position(|op| !op.id.is_empty() && e.contains(&op.id))
                {
                    Some(p) => {
                        let op = ok.remove(p);
                        bad.push((
                            op,
                            format!("conflicts with another operation in the area: {e}"),
                        ));
                    }
                    None => return Err(format!("{}: area does not generate: {e}", def.name)),
                },
            }
        };
        // A type with no values (typify's answer to a contradictory schema)
        // makes every response that names it fail at run time: refuse.
        let empty: Vec<&str> = empty_enum
            .captures_iter(&code)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        if !empty.is_empty() {
            return Err(format!(
                "{}: types with no values (fix the spec in spec/fix*.jq): {}",
                def.name,
                empty.join(", ")
            ));
        }
        let file = format!(
            "{HEADER}\n//! Generated by `cargo xtask generate` from Cloudflare's OpenAPI spec\n//! (spec/cloudflare.lock). Do not edit: change spec/ and regenerate.\n\n{code}"
        );
        io(std::fs::write(
            out_dir.join(format!("{}.rs", def.name)),
            file,
        ))?;
        bad.sort_by(|a, b| (&a.0.path, &a.0.method).cmp(&(&b.0.path, &b.0.method)));
        let report = Report {
            operations: ops.len(),
            generated: ok.len(),
            dropped: bad
                .into_iter()
                .map(|(op, why)| Dropped {
                    id: op.id.clone(),
                    method: op.method.to_uppercase(),
                    path: op.path.clone(),
                    reason: why.replace('\n', " ").chars().take(300).collect(),
                })
                .collect(),
        };
        let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
        io(std::fs::write(
            report_dir.join(format!("{}.json", def.name)),
            json,
        ))?;
        eprintln!(
            "  {}: {} generated, {} dropped ({:.0?})",
            def.name,
            report.generated,
            report.dropped.len(),
            started.elapsed()
        );
    }

    finish(&root, &areas, &by_area, total)
}

/// Feature name of an area.
fn feature(area: &str) -> String {
    area.replace('_', "-")
}

/// dropped.md, coverage.md, mod.rs and the Cargo features, from the reports
/// and generated files on disk.
fn finish(
    root: &Path,
    areas: &Areas,
    by_area: &BTreeMap<Option<usize>, Vec<Op>>,
    total: usize,
) -> Result<(), String> {
    let mut dropped = String::from(
        "# Dropped operations\n\nOperations in the generated areas that progenitor cannot take, with the reason. Generated by `cargo xtask generate`; do not edit.\n",
    );
    let mut coverage = String::from(
        "# Coverage\n\nGenerated by `cargo xtask generate`; do not edit.\n\n| Area | Feature | Operations | Generated | Dropped |\n| --- | --- | ---: | ---: | ---: |\n",
    );
    let mut modrs = format!(
        "{HEADER}\n//! The generated clients, one module per area. Written by `cargo xtask generate`.\n"
    );
    let mut features = String::new();
    let (mut generated, mut pending) = (0usize, 0usize);
    for (i, def) in areas.area.iter().enumerate() {
        let ops = by_area.get(&Some(i)).map_or(0, Vec::len);
        let file = root.join(format!("src/generated/{}.rs", def.name));
        let report = root.join(format!("spec/report/{}.json", def.name));
        if !(def.generate && file.exists()) {
            pending += ops;
            let _ = writeln!(coverage, "| {} | - | {ops} | not yet | - |", def.name);
            continue;
        }
        let f = feature(&def.name);
        let _ = writeln!(
            modrs,
            "\n#[cfg(feature = \"{f}\")]\n#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]\npub mod {};",
            def.name
        );
        let _ = writeln!(features, "{f} = []");
        let report: Option<Report> = std::fs::read(&report)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        let Some(report) = report else {
            return Err(format!(
                "{}: generated, but spec/report/{}.json is missing: regenerate it",
                def.name, def.name
            ));
        };
        generated += report.generated;
        let _ = writeln!(
            coverage,
            "| {} | `{f}` | {} | {} | {} |",
            def.name,
            report.operations,
            report.generated,
            report.dropped.len()
        );
        if !report.dropped.is_empty() {
            let _ = writeln!(
                dropped,
                "\n## {}\n\n| Operation | Method and path | Reason |\n| --- | --- | --- |",
                def.name
            );
            for d in &report.dropped {
                let _ = writeln!(
                    dropped,
                    "| `{}` | {} `{}` | {} |",
                    d.id,
                    d.method,
                    d.path,
                    d.reason.replace('|', "\\|")
                );
            }
        }
    }
    let unassigned = by_area.get(&None).map_or(0, Vec::len);
    pending += unassigned;
    if unassigned > 0 {
        let _ = writeln!(coverage, "| (no area) | - | {unassigned} | not yet | - |");
    }
    let _ = writeln!(
        coverage,
        "\n**{generated} of {total} operations generated**; {pending} are in areas not generated yet."
    );
    io(std::fs::write(root.join("spec/dropped.md"), dropped))?;
    io(std::fs::write(root.join("spec/coverage.md"), &coverage))?;
    io(std::fs::write(root.join("src/generated/mod.rs"), modrs))?;

    // The area features, between the markers in Cargo.toml.
    let cargo_path = root.join("Cargo.toml");
    let cargo = io(std::fs::read_to_string(&cargo_path))?;
    let (begin, end) = (
        "# BEGIN area features (cargo xtask generate)\n",
        "# END area features\n",
    );
    let (Some(b), Some(e)) = (cargo.find(begin), cargo.find(end)) else {
        return Err("Cargo.toml has no area feature markers".into());
    };
    let cargo = format!("{}{begin}{features}{}", &cargo[..b], &cargo[e..]);
    io(std::fs::write(cargo_path, cargo))?;
    eprintln!("{coverage}");
    Ok(())
}

/// The spec cut to these operations and every component they reach.
fn sub_spec(spec: &Value, ops: &[&Op]) -> Value {
    let mut paths = Map::new();
    for op in ops {
        let item = &spec["paths"][&op.path];
        let entry = paths.entry(op.path.clone()).or_insert_with(|| {
            let mut m = Map::new();
            if let Some(p) = item.get("parameters") {
                m.insert("parameters".into(), p.clone());
            }
            Value::Object(m)
        });
        entry
            .as_object_mut()
            .unwrap()
            .insert(op.method.clone(), item[&op.method].clone());
    }
    let paths = Value::Object(paths);
    // Reachable components.
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut todo: Vec<String> = Vec::new();
    collect_refs(&paths, &mut todo);
    let mut comps: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    while let Some(r) = todo.pop() {
        if !seen.insert(r.clone()) {
            continue;
        }
        let Some(rest) = r.strip_prefix("#/components/") else {
            continue;
        };
        let Some((kind, name)) = rest.split_once('/') else {
            continue;
        };
        let name = name.replace("~1", "/").replace("~0", "~");
        if let Some(v) = spec["components"][kind].get(&name) {
            collect_refs(v, &mut todo);
            comps
                .entry(kind.to_string())
                .or_default()
                .insert(name, v.clone());
        }
    }
    let mut components = Map::new();
    for (k, v) in comps {
        components.insert(k, Value::Object(v));
    }
    json!({
        "openapi": spec["openapi"],
        "info": spec["info"],
        "paths": paths,
        "components": components,
    })
}

fn collect_refs(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            if let Some(Value::String(r)) = m.get("$ref") {
                out.push(r.clone());
            }
            m.values().for_each(|x| collect_refs(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| collect_refs(x, out)),
        _ => {}
    }
}

/// Generates and formats one client, or says why it cannot.
fn try_generate(spec: &Value) -> Result<String, String> {
    let api: openapiv3::OpenAPI = serde_json::from_value(spec.clone())
        .map_err(|e| format!("not readable as OpenAPI 3.0: {e}"))?;
    let run = catch_unwind(AssertUnwindSafe(|| {
        let mut settings = GenerationSettings::new();
        settings.with_interface(InterfaceStyle::Positional);
        Generator::build(&settings, &api).map(|g| g.generate_sdk().into_stream().to_string())
    }));
    let tokens = match run {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => return Err(e.to_string()),
        Err(p) => {
            let msg = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default();
            return Err(format!("generator panicked: {msg}"));
        }
    };
    let mut file =
        syn::parse_file(&tokens).map_err(|e| format!("generated code does not parse: {e}"))?;
    syn::visit_mut::VisitMut::visit_file_mut(&mut PlainDocs, &mut file);
    let code = line_docs(&prettyplease::unparse(&file));
    let empty: Vec<String> = Regex::new(r"pub enum (\w+) \{\}")
        .unwrap()
        .captures_iter(&code)
        .map(|c| c[1].to_string())
        .collect();
    if !empty.is_empty() {
        return Err(format!(
            "the schema makes a type with no values (a contradictory allOf): {}",
            empty.join(", ")
        ));
    }
    Ok(code)
}

/// `/** ... */` doc blocks as `///` lines, which rustfmt does not re-indent
/// (re-indented block lines read as code to rustdoc).
fn line_docs(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut indent: Option<String> = None;
    for line in code.lines() {
        let trimmed = line.trim_start();
        if indent.is_none() && trimmed.starts_with("/**") && !trimmed.starts_with("/***") {
            let pad = line[..line.len() - trimmed.len()].to_string();
            let body = &trimmed[3..];
            if let Some(one) = body.strip_suffix("*/") {
                let _ = writeln!(out, "{pad}///{}", one.trim_end());
            } else {
                let _ = writeln!(out, "{pad}///{}", body.trim_end());
                indent = Some(pad);
            }
            continue;
        }
        if let Some(pad) = &indent {
            if let Some(last) = trimmed.strip_suffix("*/") {
                if !last.trim().is_empty() {
                    let _ = writeln!(out, "{pad}///{}", last.trim_end());
                }
                indent = None;
            } else {
                let _ = writeln!(out, "{pad}///{}", trimmed.trim_end());
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Doc comments as prose: progenitor indents its doc lines and Cloudflare's
/// descriptions carry bare code fences, both of which rustdoc would compile
/// as Rust doctests. Dedent every line and label bare fences as text.
struct PlainDocs;

impl syn::visit_mut::VisitMut for PlainDocs {
    fn visit_attribute_mut(&mut self, attr: &mut syn::Attribute) {
        if !attr.path().is_ident("doc") {
            return;
        }
        let syn::Meta::NameValue(nv) = &mut attr.meta else {
            return;
        };
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) = &nv.value
        else {
            return;
        };
        let mut open = false;
        let text: Vec<String> = s
            .value()
            .lines()
            .map(|line| {
                let t = line.trim_start();
                if let Some(lang) = t.strip_prefix("```") {
                    let fence = if !open && lang.trim().is_empty() {
                        "```text".to_string()
                    } else {
                        t.to_string()
                    };
                    open = !open;
                    fence
                } else if open {
                    line.to_string()
                } else {
                    t.to_string()
                }
            })
            .collect();
        let mut text = text.join("\n");
        if open {
            text.push_str("\n```");
        }
        nv.value = syn::parse_quote!(#text);
    }
}
