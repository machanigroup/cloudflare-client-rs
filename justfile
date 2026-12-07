# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0

# The commands CI runs: `just ci` is the local gate.

default:
    @just --list

fmt:
    cargo fmt --all

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
    cargo test --workspace --all-features

deny:
    cargo deny check

# Download the pinned spec, refuse it unless its SHA-256 matches
# spec/cloudflare.lock, fix it with spec/fix.jq, and regenerate src/generated.
regenerate:
    #!/usr/bin/env bash
    set -euo pipefail
    lock=spec/cloudflare.lock
    url="$(sed -n 's/^url = "\(.*\)"$/\1/p' "$lock")"
    want="$(sed -n 's/^sha256 = "\(.*\)"$/\1/p' "$lock")"
    mkdir -p target/spec
    curl -fsSL "$url" -o target/spec/openapi.json
    got="$(shasum -a 256 target/spec/openapi.json | cut -d' ' -f1)"
    [ "$got" = "$want" ] || { echo "spec is $got; cloudflare.lock pins $want. Review the change, then update the lock." >&2; exit 1; }
    jq -f spec/fix.jq target/spec/openapi.json | jq -f spec/fix-components.jq > target/spec/openapi.fixed.json
    cargo xtask generate --spec target/spec/openapi.fixed.json
    cargo fmt --all

ci:
    cargo fmt --all -- --check
    just clippy
    just test
