# Changelog

## Unreleased

- Generated clients for the default areas (accounts, zones, dns, workers, r2, kv, hyperdrive, rulesets, pages) and for members and tokens: 399 operations. `cargo xtask generate` runs progenitor 0.17 as a library and writes one module per area to `src/generated/`.
- `spec/fix.jq` repairs the spec before generation, `spec/areas.toml` assigns operations to areas, and `spec/dropped.md` lists the 25 operations dropped from the generated areas, with reasons.
- `http_client(&Auth)`: a reqwest client that sends the token, for any area's `Client::new_with_client(base_url, http)`.
- Fixture tests for the endpoints nebulizer filled in by hand ("Verified covered" in the README).

## 0.1.0

- Envelope helper (tolerates `"messages": null`), pagination (page and cursor), auth (API token, OAuth) and base URL.
- Spec pinned: cloudflare/api-schemas `4f22ea7c0d27`, SHA-256 in `spec/cloudflare.lock`.
