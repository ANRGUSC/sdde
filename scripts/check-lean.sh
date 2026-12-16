#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p local-results
# Make the Bool coercion explicit, replace the import/options and
# omit the discriminant attribute (no enum-to-integer casts in this model).
{ echo 'import Runtime'
  sed -n '/^namespace kernel/,$p' proofs/Kernel.lean | sed 's/ok (s.time < 2#u8)/ok (decide (s.time < 2#u8))/; /^@\[discriminant isize\]$/d'
} > local-results/Extracted.lean
cp proofs/{Runtime,Properties}.lean local-results/
cd local-results
export LEAN_PATH=.
lean -o Runtime.olean Runtime.lean
lean -o Extracted.olean Extracted.lean
lean -DwarningAsError=true Properties.lean
