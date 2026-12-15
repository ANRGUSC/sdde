#!/usr/bin/env bash
# Run the exact finite-model checks and compare with the archived stdout.
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
for cmd in cargo node diff; do
  command -v "$cmd" >/dev/null || { printf 'Required command not found: %s\n' "$cmd" >&2; exit 127; }
done
out=local-results
mkdir -p -- "$out"
cargo run --locked --quiet --manifest-path model-check/Cargo.toml | tee "$out/stateright-tl.txt"
node model.mjs | tee "$out/independent-graph.jsonl"
diff -u evidence/stateright-tl.txt "$out/stateright-tl.txt"
diff -u evidence/independent-graph.jsonl "$out/independent-graph.jsonl"
printf 'Both outputs match the archived evidence.\n'
