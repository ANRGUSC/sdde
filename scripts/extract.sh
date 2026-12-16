#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p local-results
charon rustc --preset=aeneas --dest-file local-results/kernel.llbc -- \
  --cfg sdde_extract --crate-type lib --edition=2021 model-check/src/kernel.rs
aeneas -backend lean -dest proofs -use-lean-modules false local-results/kernel.llbc
