# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0

default:
    @just --list

fmt:
    cargo fmt --all

clippy:
    cargo clippy --all-targets --all-features -- -D warnings

test:
    cargo test --all-features

# Download the pinned spec and refuse it unless its SHA-256 matches spec/cloudflare.lock.
regenerate:
    #!/usr/bin/env bash
    set -euo pipefail
    lock=spec/cloudflare.lock
    url="$(sed -n 's/^url = "\(.*\)"$/\1/p' "$lock")"
    want="$(sed -n 's/^sha256 = "\(.*\)"$/\1/p' "$lock")"
    tmp="$(mktemp)"; trap 'rm -f "$tmp"' EXIT
    curl -fsSL "$url" -o "$tmp"
    got="$(shasum -a 256 "$tmp" | cut -d' ' -f1)"
    [ "$got" = "$want" ] || { echo "spec is $got; cloudflare.lock pins $want" >&2; exit 1; }
    echo "spec verified: $want (code generation not wired yet)"

ci:
    cargo fmt --all -- --check
    just clippy
    just test
