# Verifying a Soroban dual-deposit escrow

**[Explore Protocol Rosetta](https://anrgusc.github.io/sdde/)** · [Technical report](docs/sdde.pdf) · [Lean proofs and reproduction](proofs/README.md)

Try both escrow models and compare the Stateright-TL verdicts with Lean proofs and infinite counterexamples. Both methods use the [same Rust transition function](model-check/src/kernel.rs). Charon and Aeneas extract that model. The [standalone Lean runtime](proofs/Runtime.lean) interprets its checked arithmetic. Run `bash scripts/check-lean.sh` with Lean 4.36.0.

This case study uses [Stateright-TL](https://github.com/ANRGUSC/stateright-tl) to distinguish **correct settlement** from **guaranteed progress**. The repository contains a Rust smart contract for Stellar's Soroban platform, a separate Rust model, a reproducibility script, and recorded evidence. The [findings report](docs/model-checking-report.pdf) explains what was checked and where the guarantees stop.

> Research prototype. Not audited, not deployed, and not suitable for real funds.

## The contract

The buyer and seller each contribute deposit **D**, with **D > P**, where **P** is the purchase price. After both deposit, the buyer can approve. The buyer receives **D − P** and the seller **D + P**. For the worked case **D = 5, P = 2**, the two contributions total 10 and the final payouts are 3 and 7.

| Entry point | Behavior |
| --- | --- |
| Constructor | Sets distinct parties, an asset, price and deposit; checks that amounts are valid and 2D fits. |
| `buyer_deposit`, `seller_deposit` | Require the designated party's authorization and accept its deposit once. |
| `approve` | Requires buyer authorization and both deposits; records one settlement and pays both parties. |
| `status` | Reads the two funding flags and the settlement flag. |

The reference contract has **no expiry or refund**. The expiry experiment is a change to the abstract model only, not an entry point in the deployed-language contract.

## Files and evidence

The [LaTeX report source](report/sdde.tex) builds with `pdflatex -output-directory=docs report/sdde.tex` (run twice). The [interactive page](docs/index.html) is served from this branch’s docs folder.

| Path | Role |
| --- | --- |
| `src/lib.rs`, `Cargo.toml`, `Cargo.lock` | Contract source, native SDK test, optional Wasm test, pinned dependencies. |
| `model-check/src/main.rs` | **Checker input:** initial state, action enumeration, model constants, temporal formulas and fairness assumptions. |
| `model-check/Cargo.toml`, `model-check/Cargo.lock` | Pin the checker and its dependencies, including Stateright-TL at `0dd29efec94915701699186725b6426235737f91`. |
| `scripts/run-model-checks.sh` | **Runner:** executes both checks and compares fresh stdout with the recorded output. |
| `model.mjs` | Independent finite graph enumeration and accounting check, not a second temporal-logic engine. |
| `evidence/stateright-tl.txt`, `evidence/independent-graph.jsonl` | **Recorded output:** verdicts and trace dimensions, plus independent graph counts. |
| `evidence/sdk-tests.txt`, `evidence/toolchain.txt` | Native SDK test record and toolchain from the original runs. |
| `docs/model-checking-report.pdf` | Experimental design, verdicts, examples and limitations. |

## Reproduce locally

From the repository root, on a system with Bash, Rust/Cargo, Git and Node.js:

```sh
bash scripts/run-model-checks.sh
cargo test --locked
```

Cargo may download dependencies on the first run. The runner writes fresh results to `local-results/`, exits nonzero on a changed verdict or output, and leaves archived evidence untouched. To run only the independent check: `node model.mjs`. Nothing deploys a contract or contacts a ledger.

Optional compiled-Wasm smoke test (Stellar CLI 25.2.0 or newer; not part of the recorded test evidence):

```sh
rustup target add wasm32v1-none
stellar contract build --locked --optimize=false
DDE_WASM="$PWD/target/wasm32v1-none/release/soroban_dde.wasm" \
  cargo test --locked both_funding_orders_in_compiled_wasm -- --ignored
```

The recorded native Soroban SDK test passed for both funding orders, checked the 3/7/0 final balances (buyer/seller/escrow), and rejected premature approval, duplicate funding and repeated settlement. The SDK harness uses simulated tokens and mocked authorization; it does not validate production authorization or deployment behavior.

## What the checker found

| Case | States / edges | Outcome |
| --- | ---: | --- |
| Reference model | 15 / 40 | Accounting, payouts, terminal outcome and the settlement guard hold. Fully funded escrow can wait forever without buyer approval. Settlement holds under weak fairness of approval. |
| Deadline variant | 18 / 41 | The same safety checks hold. After expiry, a funded escrow can wait forever without a refund invocation. Recovery holds under weak fairness of refund. |

Both unconditional liveness failures were replayed against the corresponding model, each with a four-step prefix and one-step idle cycle. In the deadline model, time advances only through explicit ticks; funding and approval stop at time 2. Refund is enabled at time 2 while pending if at least one party funded, including partial funding. Weak fairness rules out ignoring a continuously enabled action forever; it is not a promise that a party will act, a transaction will be included, or time will advance.

The model explores all reachable states **within these finite inputs**: one escrow, two fixed parties, D = 5, P = 2, time 0 through 2, and exact successful token movements. Its terminal accounting tracks only accepted deposits. It does not model unsolicited transfers, storage archival, fees, gas/budget limits, or the full authorization tree. No Rust-to-model or Wasm-to-model correspondence theorem is claimed. The findings concern modeled settlement and recovery, not delivery or incentive compatibility.

## Provenance and licensing

The Rust contract reimplements the intended lifecycle of ANRG's [illustrative Solidity contract](https://github.com/ANRGUSC/dual-deposit-escrow-contract-simple). The [Asgaonkar and Krishnamachari ICBC 2019 paper](https://anrg.usc.edu/www/papers/Dual_Deposit_ICBC_2019.pdf) gives the broader dual-deposit mechanism and incentive context; those claims were not evaluated here.

The original materials in this repository are provided under the [BSD 3-Clause License](LICENSE). Third-party projects referenced or fetched as dependencies retain their own licenses; their source is not bundled.

## Contributing

We welcome contributions, including AI-assisted work. See [CONTRIBUTING.md](CONTRIBUTING.md) for project-specific starting points and review guidelines.
