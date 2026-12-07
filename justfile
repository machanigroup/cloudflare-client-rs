# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0

# The commands CI runs: `just ci` is the local gate.

default:
    @just --list

fmt:
    cargo fmt --all

# The default areas and Workers Builds, with the tests. Checking every area
# in one build needs a lot of memory: clippy-areas checks them one by one.
clippy:
    cargo clippy --workspace --all-targets --features workers-builds,graphql-analytics -- -D warnings

# Each generated area alone (library only), two jobs at a time.
clippy-areas:
    #!/usr/bin/env bash
    set -euo pipefail
    for f in $(sed -n '/# BEGIN area features/,/# END area features/s/^\([a-z0-9-]*\) = \[\]$/\1/p' Cargo.toml); do
      echo "== $f"
      CARGO_BUILD_JOBS=2 cargo clippy -q --no-default-features --features "$f" -- -D warnings
    done

test:
    cargo test --workspace --features workers-builds,graphql-analytics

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
