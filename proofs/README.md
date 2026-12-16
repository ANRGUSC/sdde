# Checking the escrow proofs

From the repository root run `bash scripts/check-lean.sh` with Lean 4.36.0
on PATH. This requires only Lean and its standard library. Compare the
printed dependencies with [the recorded run](../evidence/lean.txt).
The kernel checks the finite certificate by reduction (`decide +kernel`).
There are no admitted obligations or native evaluation axioms.

For a fresh translation install Charon 0.1.338 (3f69bd9f4c823f77943875ae377a43b7e2c3117a)
and Aeneas nightly-2026.12.10-0a8562f. Put charon, charon-driver and aeneas
on PATH and use the nightly Rust compiler paired with Charon.

```sh
rustup toolchain install nightly-2026-11-25 --component rustc-dev,llvm-tools,rust-src
export RUSTUP_TOOLCHAIN=nightly-2026-11-25
export LD_LIBRARY_PATH="$(rustc --print sysroot)/lib:${LD_LIBRARY_PATH:-}"
bash scripts/extract.sh
git diff --exit-code -- proofs/Kernel.lean
bash scripts/check-lean.sh
```

The extraction flag suppresses only derived traits. Stateright-TL calls the
same Rust function for action enumeration and successors. The independent
Rust predicates and Lean specifications should be reviewed together.
The initial state in Lean corresponds to Rust's derived Default.

## What the checker imports

Kernel.lean is raw Aeneas output. The script places a copy in local-results,
replacing the Aeneas preamble with Runtime.lean, dropping the unused enum
discriminant annotation and spelling out the Prop-to-Bool coercion with
`decide` in the time comparison. See the entire adaptation in check-lean.sh.
This standalone interpretation uses bounded naturals and checked operations.
An outer none represents arithmetic failure. Inner none means a disabled
action. The certificate rejects outer failures on every candidate state and
action. There is no machine-checked equivalence to the full Aeneas library,
the Rust compiler or the Soroban host. Revisit the runtime if the extracted
fragment changes.

## Reading the proof

Start at Run, WeakFair and LeadsTo in Properties.lean. The action and target
depend on the mode. The inductive region contains five balance patterns per
clock value plus three possible refunds at expiry in deadline mode. Closure
suffices, so the proof does not rely on the graph counts reported by Rust.
The false claims have an explicit infinite witness, stalled, in both modes.
