# cloudflare-client

A Rust client for the Cloudflare API v4, generated with
[progenitor](https://github.com/oxidecomputer/progenitor) from Cloudflare's
official OpenAPI schemas ([cloudflare/api-schemas](https://github.com/cloudflare/api-schemas),
BSD-3-Clause), plus hand-written helpers for the response envelope,
pagination and authentication.

> [!IMPORTANT]
> 3,363 of 3,976 operations are generated. cloudforce_one (301 operations)
> is not: the generator does not finish on it (see `spec/areas.toml`).

## Coverage

Spec: cloudflare/api-schemas commit `4f22ea7c0d279a3b0e4903c04b851d383fc10771`
(`spec/cloudflare.lock`, SHA-256 pinned): 3,976 operations.

| Area | Feature | Operations | Generated | Dropped |
| --- | --- | ---: | ---: | ---: |
| tokens | `tokens` | 16 | 16 | 0 |
| members | `members` | 5 | 5 | 0 |
| accounts | `accounts` | 18 | 18 | 0 |
| dns | `dns` | 82 | 80 | 2 |
| zones | `zones` | 18 | 17 | 1 |
| workers_builds | `workers-builds` | 41 | 40 | 1 |
| workers | `workers` | 148 | 128 | 20 |
| r2 | `r2` | 39 | 39 | 0 |
| kv | `kv` | 14 | 13 | 1 |
| hyperdrive | `hyperdrive` | 9 | 9 | 0 |
| rulesets | `rulesets` | 48 | 48 | 0 |
| pages | `pages` | 27 | 26 | 1 |
| d1 | `d1` | 18 | 18 | 0 |
| queues | `queues` | 28 | 28 | 0 |
| ssl | `ssl` | 88 | 88 | 0 |
| zone_settings | `zone-settings` | 82 | 81 | 1 |
| cache | `cache` | 31 | 31 | 0 |
| registrar | `registrar` | 23 | 23 | 0 |
| email_routing | `email-routing` | 49 | 49 | 0 |
| waf | `waf` | 100 | 95 | 5 |
| api_shield | `api-shield` | 74 | 69 | 5 |
| load_balancers | `load-balancers` | 78 | 78 | 0 |
| access | `access` | 231 | 206 | 25 |
| gateway | `gateway` | 231 | 132 | 99 |
| devices | `devices` | 152 | 152 | 0 |
| tunnels | `tunnels` | 49 | 49 | 0 |
| cloudforce_one | - | 301 | not yet | - |
| intel | `intel` | 234 | 193 | 41 |
| magic | `magic` | 197 | 197 | 0 |
| addressing | `addressing` | 46 | 45 | 1 |
| ai | `ai` | 138 | 112 | 26 |
| ai_gateway | `ai-gateway` | 80 | 80 | 0 |
| email_security | `email-security` | 75 | 75 | 0 |
| realtime | `realtime` | 81 | 69 | 12 |
| stream | `stream` | 56 | 49 | 7 |
| images | `images` | 39 | 32 | 7 |
| workflows | `workflows` | 27 | 27 | 0 |
| pipelines | `pipelines` | 73 | 72 | 1 |
| containers | `containers` | 55 | 55 | 0 |
| secrets_store | `secrets-store` | 12 | 12 | 0 |
| logs | `logs` | 94 | 90 | 4 |
| alerting | `alerting` | 29 | 29 | 0 |
| analytics | `analytics` | 32 | 26 | 6 |
| billing | `billing` | 123 | 106 | 17 |
| radar | `radar` | 279 | 279 | 0 |
| spectrum | `spectrum` | 10 | 10 | 0 |
| waiting_rooms | `waiting-rooms` | 25 | 25 | 0 |
| page_shield | `page-shield` | 13 | 13 | 0 |
| bot_management | `bot-management` | 14 | 14 | 0 |
| rules | `rules` | 40 | 39 | 1 |
| custom_pages | `custom-pages` | 27 | 27 | 0 |
| iam | `iam` | 140 | 121 | 19 |
| web3 | `web3` | 12 | 4 | 8 |
| other | `other` | 25 | 24 | 1 |

**3363 of 3976 operations generated**; 301 are in areas not generated yet.

Every operation in a generated area is generated unless progenitor cannot
take it. Those are listed with the reason in [spec/dropped.md](spec/dropped.md).
Most are multipart uploads (Worker script and version uploads) and
endpoints that return several media types (script content downloads).

Each area is a module behind the cargo feature in the table (an area's name
with `-` for `_`). Default features: `accounts`, `zones`, `dns`, `workers`, `r2`,
`kv`, `hyperdrive`, `rulesets`, `pages`. Every other area is opt-in.

> [!NOTE]
> The generated code is large (25 MB across all areas), so enable only the
> areas you use: turn off default features and list them.

## Verified covered

These endpoints were missing from, or broken in, the third-party `cloudflare`
0.14 crate. Each one is generated here, and two kinds of test cover them:

- `tests/gaps.rs` reads a recorded response for each one into the generated type.
- `tests/clients.rs` calls each generated method against a local mock server
  (wiremock) with the recorded response. It checks the path, the Bearer token
  and the query that each method sends, and the value it returns.

There are no live API calls.

| Endpoint | Method | Notes |
| --- | --- | --- |
| List Worker scripts | `workers::Client::worker_script_list_workers` | |
| Script settings and bindings | `workers::Client::worker_script_get_settings` | `images`, `ratelimit` and `json` bindings each read as their own variant; secret bindings without `text` read |
| Workers custom domains | `workers::Client::workers_domains_list` | `"messages": null` reads |
| workers.dev subdomain | `workers::Client::worker_subdomain_get_subdomain` | |
| Hyperdrive configs | `hyperdrive::Client::list_hyperdrive` | the origin reads without its write-only password |
| Zones | `zones::Client::zones_get` | |
| Workers Builds triggers | `workers_builds::Client::list_triggers_by_script` (feature `workers-builds`) | Builds' string `messages` read in the envelope too |
| DNS records, including CAA, HTTPS and SVCB | `dns::Client::dns_records_for_a_zone_list_dns_records` | one record type with `type` as a string and typed `data`, so new record types still read |


## GraphQL analytics

Cloudflare's analytics are a GraphQL API, not part of the OpenAPI spec. The
`graphql-analytics` feature adds a small hand-written module,
`cloudflare_client::graphql`, with three typed queries:

| Method | Dataset | Rows |
| --- | --- | --- |
| `Analytics::workers_daily` | `workersInvocationsAdaptive` | requests, errors and subrequests per `scriptName` per day |
| `Analytics::r2_operations` | `r2OperationsAdaptiveGroups` | requests per bucket, `actionType` and day |
| `Analytics::r2_storage` | `r2StorageAdaptiveGroups` | objects, uploads, payload and metadata bytes per bucket and day (the day's maximum) |

Each query filters by account and a `[since, until)` datetime range, and
returns up to 10,000 rows. The module also has helpers for the free tiers:

- `daily_requests` sums all scripts per UTC day, for comparing against
  `WORKERS_FREE_DAILY_REQUESTS` (100,000 a day, reset at 00:00 UTC).
- `r2_class` and `r2_operations_by_class` sort R2 actions into Class A,
  Class B and free operations, for comparing against
  `R2_FREE_CLASS_A_PER_MONTH` and `R2_FREE_CLASS_B_PER_MONTH`.
- `r2_latest_storage_bytes` sums the latest day's bytes, for comparing
  against `R2_FREE_STORAGE_BYTES`.
- `last_days` and `month_to_date` build UTC windows.

The token needs the Account Analytics read permission. The queries are tested
against a local mock server with recorded example responses
(`tests/graphql.rs`), not against the live API.

> [!NOTE]
> The free-tier numbers are constants in the crate (Workers Free: 100,000
> requests a day; R2: 10 GB-month, 1 million Class A and 10 million Class B
> operations a month). Check them against Cloudflare's pricing pages when it
> matters.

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
