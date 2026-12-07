# Changelog

## Unreleased

- wiremock tests through the generated clients (`tests/clients.rs`):
  - every nebulizer gap endpoint
  - integer pagination parameters
  - typed API errors
  - paging through `ResultInfo`
- `ResultInfo::next` now uses `total_count` with `per_page` when `total_pages` is missing. Before, it kept asking for pages past the end whenever each page was full.

- The large areas radar, magic, gateway and access are generated: 3,363 of 3,976 operations in all. cloudforce_one is not generated, because the generator ran for over 20 minutes on it without finishing.
- Spec fix: pagination query parameters (`page`, `per_page`, `limit`, `offset` and the like) are integers, so the client sends `page=1`, not `page=1.0`. Every area is regenerated with it.
- `graphql-analytics` feature: `cloudflare_client::graphql` with typed queries for daily Worker invocations per script, and for R2 operations and storage. It also has free-tier helpers: Workers Free daily requests and R2 Class A/B and storage. Tested with wiremock against recorded fixtures.
- chrono's `clock` feature is on, so callers can use `Utc::now()`.

- 40 more areas generated, 2,549 of 3,976 operations in all (see the README's coverage table); the largest five (access, gateway, cloudforce_one, magic, radar) follow.
- `cargo xtask generate --only <areas> --jobs <n>`: one area at a time, at most two threads by default; per-area reports in `spec/report/`, from which `spec/coverage.md`, `spec/dropped.md`, `src/generated/mod.rs` and the area features in `Cargo.toml` are written.
- Spec fixes: path parameters are never nullable; components whose names collide as Rust types get a suffix.
- Workers Builds triggers verified covered; the envelope reads messages sent as plain strings.

- Generated clients for the default areas (accounts, zones, dns, workers, r2, kv, hyperdrive, rulesets, pages) and for members and tokens: 399 operations. `cargo xtask generate` runs progenitor 0.17 as a library and writes one module per area to `src/generated/`.
- `spec/fix.jq` repairs the spec before generation, `spec/areas.toml` assigns operations to areas, and `spec/dropped.md` lists the 25 operations dropped from the generated areas, with reasons.
- `http_client(&Auth)`: a reqwest client that sends the token, for any area's `Client::new_with_client(base_url, http)`.
- Fixture tests for the endpoints nebulizer filled in by hand ("Verified covered" in the README).

## 0.1.0

- Envelope helper (tolerates `"messages": null`), pagination (page and cursor), auth (API token, OAuth) and base URL.
- Spec pinned: cloudflare/api-schemas `4f22ea7c0d27`, SHA-256 in `spec/cloudflare.lock`.
