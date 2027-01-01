#!/bin/sh
# Execute each consumer in a separate Cargo invocation to avoid feature unification.
set -eu
cd "$(dirname "$0")"
numeric=$(cargo run --quiet)
handles=$(cargo run --quiet --features calc)
cargo run --quiet --features calc -- "$numeric"
cargo run --quiet -- "$handles"
