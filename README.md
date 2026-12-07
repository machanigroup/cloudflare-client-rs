# cloudflare-client

A Rust client for the Cloudflare API v4, to be generated with progenitor from
Cloudflare's OpenAPI schemas ([cloudflare/api-schemas](https://github.com/cloudflare/api-schemas), BSD-3-Clause).

> [!IMPORTANT]
> Work in progress. This release has the pinned spec and the hand-written
> helpers only. The generated operations are not in it yet.

## Coverage

- Spec: commit `4f22ea7c0d279a3b0e4903c04b851d383fc10771`, 3,976 operations. Generated: 0 so far.
- Hand-written: response envelope (`unwrap`, tolerant of `"messages": null`), pagination (`ResultInfo::next`, page and cursor), `Auth` (API token, OAuth), `DEFAULT_BASE_URL`.

## Install

```toml
cloudflare-client = { git = "https://github.com/machanigroup/cloudflare-client-rs", tag = "v0.1.0" }
```

## Example

```rust
let (zones, info) = cloudflare_client::unwrap::<serde_json::Value>(body)?;
if let Some(next) = info.and_then(|i| i.next()) { /* request the next page */ }
```

## Regenerate

`just regenerate` downloads the spec and refuses it unless its SHA-256 matches `spec/cloudflare.lock`.

## Checks

`just ci` (fmt, clippy -D warnings, test).

## License

Copyright 2026 Machani Group. Apache-2.0, see LICENSE.
