# cloudflare-client

A Rust client for the Cloudflare API v4, generated with
[progenitor](https://github.com/oxidecomputer/progenitor) from Cloudflare's
official OpenAPI schemas ([cloudflare/api-schemas](https://github.com/cloudflare/api-schemas),
BSD-3-Clause), plus hand-written helpers for the response envelope,
pagination and authentication.

> [!IMPORTANT]
> Work in progress: this release has the default areas. The other areas,
> GraphQL analytics and mock-server tests come in the next releases.

## Coverage

Spec: cloudflare/api-schemas commit `4f22ea7c0d279a3b0e4903c04b851d383fc10771`
(`spec/cloudflare.lock`, SHA-256 pinned): 3,976 operations.

| Area | Operations | Generated | Dropped |
| --- | ---: | ---: | ---: |
| tokens | 16 | 16 | 0 |
| members | 5 | 5 | 0 |
| accounts | 18 | 18 | 0 |
| dns | 82 | 80 | 2 |
| zones | 18 | 17 | 1 |
| workers_builds | 41 | not yet | - |
| workers | 148 | 128 | 20 |
| r2 | 39 | 39 | 0 |
| kv | 14 | 13 | 1 |
| hyperdrive | 9 | 9 | 0 |
| rulesets | 48 | 48 | 0 |
| pages | 27 | 26 | 1 |
| (no area yet) | 3511 | not yet | - |

**399 of 3976 operations generated**; 3552 are in areas not generated yet.

Every operation in a generated area is generated unless progenitor cannot
take it. Those are listed with the reason in [spec/dropped.md](spec/dropped.md).
Most are multipart uploads (Worker script and version uploads) and
endpoints that return several media types (script content downloads).

Each area is a module behind a cargo feature of the same name (`workers_builds`
is `workers-builds`). Default features: `accounts`, `zones`, `dns`, `workers`,
`r2`, `kv`, `hyperdrive`, `rulesets`, `pages`. Also available: `members`, `tokens`.

> [!NOTE]
> The generated code is large (rulesets and workers are about 1.5 MB each),
> so a first build with all default features takes a few minutes. Turn off
> default features and enable only the areas you use.

## Verified covered

These endpoints were missing from, or broken in, the third-party `cloudflare`
0.14 crate. Each one is generated here, and `tests/gaps.rs` reads a
recorded response for each into the generated type.

| Endpoint | Method | Notes |
| --- | --- | --- |
| List Worker scripts | `workers::Client::worker_script_list_workers` | |
| Script settings and bindings | `workers::Client::worker_script_get_settings` | `images`, `ratelimit` and `json` bindings each read as their own variant; secret bindings without `text` read |
| Workers custom domains | `workers::Client::workers_domains_list` | `"messages": null` reads |
| workers.dev subdomain | `workers::Client::worker_subdomain_get_subdomain` | |
| Hyperdrive configs | `hyperdrive::Client::list_hyperdrive` | the origin reads without its write-only password |
| Zones | `zones::Client::zones_get` | |
| DNS records, including CAA, HTTPS and SVCB | `dns::Client::dns_records_for_a_zone_list_dns_records` | one record type with `type` as a string and typed `data`, so new record types still read |

Pending: Workers Builds triggers (`workers-builds` area, next release).

## Install

As a git dependency, pinned to a tag (not published to crates.io):

```toml
[dependencies]
cloudflare-client = { git = "https://github.com/machanigroup/cloudflare-client-rs", tag = "v0.2.0" }
# or only what you use:
# cloudflare-client = { git = "...", tag = "v0.2.0", default-features = false, features = ["dns", "workers"] }
```

## Auth

An API token or an OAuth access token, both sent as `Authorization: Bearer`.
`http_client` builds a reqwest client that sends it, and every area's
`Client::new_with_client(base_url, http)` takes it with a base URL of your choice
(`DEFAULT_BASE_URL` is `https://api.cloudflare.com/client/v4`).
Read the token from the environment or a secret store; never hard-code it.

## Example

```rust,no_run
use cloudflare_client::{Auth, DEFAULT_BASE_URL, http_client, zones};

# async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
let token = std::env::var("CLOUDFLARE_API_TOKEN")?;
let http = http_client(&Auth::ApiToken(token))?;
let client = zones::Client::new_with_client(DEFAULT_BASE_URL, http);
let page = client
    .zones_get(None, None, None, None, None, None, None, None, None, None)
    .await?
    .into_inner();
# let _ = page; Ok(()) }
```

Every generated response type is Cloudflare's envelope
(`success`, `errors`, `messages`, `result`, `result_info`). For a raw body,
`cloudflare_client::unwrap::<T>(&bytes)` returns the result and `ResultInfo`,
or the API's errors when `success` is false. `ResultInfo::next()` returns the
next page (page number or cursor), or `None` at the end.

## Regenerate

```sh
just regenerate
```

This downloads the spec pinned in `spec/cloudflare.lock` and refuses it unless
its SHA-256 matches. It then applies `spec/fix.jq` and `spec/fix-components.jq`
(generic repairs, each with its reason) and runs `cargo xtask generate`, which:

- assigns operations to areas (`spec/areas.toml`)
- tries each operation on its own and drops what progenitor cannot take
  (`spec/dropped.md`)
- refuses any type with no values
- writes `src/generated/<area>.rs` and `spec/coverage.md`

To move to a newer spec, change the commit, URL and SHA-256 in the lock
deliberately and regenerate.

## Checks

`just ci` runs fmt, clippy with `-D warnings`, and the tests. It is the gate;
the GitHub Actions workflow runs the same thing.

## License

Copyright 2026 Machani Group. Apache-2.0, see [LICENSE](LICENSE).
The generated code is derived from Cloudflare's OpenAPI schemas (BSD-3-Clause).
