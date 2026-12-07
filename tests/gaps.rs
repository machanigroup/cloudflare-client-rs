// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The endpoints that the third-party `cloudflare` crate could not serve
//! (see the README, "Verified covered"): each response, recorded in
//! tests/fixtures with example values, reads into the generated type, and the
//! generated method exists with the expected signature.

#![cfg(all(
    feature = "workers",
    feature = "hyperdrive",
    feature = "zones",
    feature = "dns"
))]

use cloudflare_client::{Page, dns, hyperdrive, workers, zones};
use serde::de::DeserializeOwned;

fn fixture<T: DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let body = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&body).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn json<T: serde::Serialize>(v: &T) -> serde_json::Value {
    serde_json::to_value(v).unwrap()
}

#[test]
fn worker_scripts_list() {
    let r: workers::types::WorkersScriptResponseCollection = fixture("workers_scripts_list.json");
    assert_eq!(json(&r)["result"][0]["id"], "my-worker");
}

#[test]
fn worker_script_settings_with_images_ratelimit_and_json_bindings() {
    let r: workers::types::WorkersScriptAndVersionSettingsResponse =
        fixture("workers_script_settings.json");
    let v = json(&r);
    let bindings = v["result"]["bindings"].as_array().expect("bindings");
    assert_eq!(bindings.len(), 8);
    // Each binding lands in its own variant, not a neighbour that also fits.
    let raw: serde_json::Value = fixture("workers_script_settings.json");
    let kinds: Vec<&str> = raw["result"]["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            let item: workers::types::WorkersBindingItem =
                serde_json::from_value(b.clone()).unwrap();
            use workers::types::WorkersBindingItem as B;
            match item {
                B::Images(_) => "images",
                B::Ratelimit(_) => "ratelimit",
                B::Json(_) => "json",
                B::KvNamespace(_) => "kv_namespace",
                B::R2Bucket(_) => "r2_bucket",
                B::Hyperdrive(_) => "hyperdrive",
                B::SecretText(_) => "secret_text",
                B::PlainText(_) => "plain_text",
                _ => "other",
            }
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "images",
            "ratelimit",
            "json",
            "kv_namespace",
            "r2_bucket",
            "hyperdrive",
            "secret_text",
            "plain_text"
        ]
    );
    assert_eq!(v["result"]["placement"]["mode"], "smart");
}

#[test]
fn worker_custom_domains_with_null_messages() {
    let r: workers::types::WorkersDomainsListResponse =
        fixture("workers_domains_list_messages_null.json");
    assert_eq!(json(&r)["result"][0]["hostname"], "app.example.com");
    // The hand-written envelope reads it too.
    let body = std::fs::read(format!(
        "{}/tests/fixtures/workers_domains_list_messages_null.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let (result, _) = cloudflare_client::unwrap::<serde_json::Value>(&body).unwrap();
    assert_eq!(result.unwrap()[0]["service"], "my-worker");
}

#[test]
fn workers_dev_subdomain() {
    let r: workers::types::WorkerSubdomainGetSubdomainResponse = fixture("workers_subdomain.json");
    assert_eq!(json(&r)["result"]["subdomain"], "example-subdomain");
}

#[test]
fn hyperdrive_configs() {
    let r: hyperdrive::types::ListHyperdriveResponse = fixture("hyperdrive_list.json");
    let v = json(&r);
    assert_eq!(v["result"][0]["name"], "example-hyperdrive");
    assert_eq!(v["result"][0]["origin"]["host"], "database.example.com");
}

#[test]
fn zones_list() {
    let r: zones::types::ZonesGetResponse = fixture("zones_list_minimal.json");
    let v = json(&r);
    assert_eq!(v["result"][0]["name"], "example.com");
    let info: cloudflare_client::ResultInfo =
        serde_json::from_value(v["result_info"].clone()).unwrap();
    assert_eq!(info.next(), None);
}

#[test]
fn dns_records_including_caa_https_svcb() {
    let r: dns::types::DnsRecordsDnsResponseList = fixture("dns_records_caa_https_svcb.json");
    let v = json(&r);
    let types: Vec<&str> = v["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["type"].as_str().unwrap())
        .collect();
    assert_eq!(types, ["CAA", "HTTPS", "SVCB", "A"]);
    assert_eq!(v["result"][0]["data"]["tag"], "issue");
    assert_eq!(v["result"][1]["data"]["value"], "alpn=\"h3,h2\"");
    let info: cloudflare_client::ResultInfo =
        serde_json::from_value(v["result_info"].clone()).unwrap();
    assert!(!matches!(info.next(), Some(Page::Number(_))));
}

/// The methods nebulizer calls exist, take a base URL of the caller's choice
/// and the authenticated reqwest client. Not called: no network in tests.
#[allow(dead_code, clippy::let_underscore_future)]
fn methods_exist() {
    let http =
        cloudflare_client::http_client(&cloudflare_client::Auth::ApiToken("t".into())).unwrap();
    const ID: &str = "023e105f4ecef8ad9ca31a8372d0c353";
    let acc: workers::types::WorkersIdentifier = String::from(ID).try_into().unwrap();
    let script: workers::types::WorkersScriptName = String::from("my-worker").try_into().unwrap();
    let w = workers::Client::new_with_client("http://127.0.0.1:1", http.clone());
    let _ = w.worker_script_list_workers(&acc, None);
    let _ = w.worker_script_get_settings(&acc, &script);
    let _ = w.workers_domains_list(&acc, None, None, None, None, None, None, None);
    let _ = w.worker_subdomain_get_subdomain(&acc);
    let hacc: hyperdrive::types::HyperdriveIdentifier = String::from(ID).try_into().unwrap();
    let h = hyperdrive::Client::new_with_client("http://127.0.0.1:1", http.clone());
    let _ = h.list_hyperdrive(&hacc, None, None);
    let z = zones::Client::new_with_client("http://127.0.0.1:1", http.clone());
    let _ = z.zones_get(None, None, None, None, None, None, None, None, None, None);
}

/// Workers Builds triggers (feature `workers-builds`).
#[cfg(feature = "workers-builds")]
mod workers_builds_triggers {
    use cloudflare_client::workers_builds;

    #[test]
    fn triggers_by_script() {
        let r: workers_builds::types::ListTriggersByScriptResponse =
            super::fixture("workers_builds_triggers_by_script.json");
        let v = super::json(&r);
        assert_eq!(v["result"][0]["trigger_name"], "Deploy production");
        assert_eq!(v["result"][0]["repo_connection"]["provider_type"], "github");
        // Builds reports its messages as strings; the envelope reads them.
        let body = std::fs::read(format!(
            "{}/tests/fixtures/workers_builds_triggers_by_script.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let env: cloudflare_client::Envelope<serde_json::Value> =
            serde_json::from_slice(&body).unwrap();
        assert_eq!(env.messages[0].message, "Successful request");
    }

    #[allow(dead_code, clippy::let_underscore_future)]
    fn method_exists() {
        let http =
            cloudflare_client::http_client(&cloudflare_client::Auth::ApiToken("t".into())).unwrap();
        let c = workers_builds::Client::new_with_client("http://127.0.0.1:1", http);
        let acc: workers_builds::types::BuildsAccountId =
            "023e105f4ecef8ad9ca31a8372d0c353".parse().unwrap();
        let script: workers_builds::types::BuildsExternalScriptId =
            "2f3c9b1e6d4a4f0e8b7c5a9d1e2f3a4b".parse().unwrap();
        let _ = c.list_triggers_by_script(&acc, &script);
    }
}
