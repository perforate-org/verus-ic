# Prior art survey (2026-11-09)

Question: does a project already provide **Verus-verified, reusable primitives for Internet
Computer stable memory and canister boundaries**, or occupy the `verus-ic` name?

Method: GitHub repository search (queries below), the `crates.io` search API and exact-name
sparse-index lookups, plus the `dfinity` and `verus-lang` organisations. Searches look at
repository names/descriptions and crate metadata, not code contents; private repositories are
invisible to this survey.

## Result

**No existing project provides this layer, and the `verus-ic` name is unclaimed.**

- GitHub repository search for `verus-ic`: 0 results. `verus internet computer`: 0.
  `ic-stable-structures verus`: 0. `dfinity formal verification`: 0.
- `crates.io` sparse index (exact names): `verus-ic`, `verus_ic`, `ic-verus`, `ic_verus`,
  `verus-canister`, `verus-stable` are all 404 (unpublished) as of 2026-11-09.
- The `verus` search returns 118 crates, all toolchain/tooling or non-IC verified libraries.

## Nearest neighbours and differentiation

| Project / crates | What it is | Why it is not this project |
| --- | --- | --- |
| `dfinity/formal-models` (2026, 9★) | TLA+ and Tamarin models of IC components and canisters; models platform and canister protocols | Protocol/state-machine level, not Rust code; repository not open to contributions. Complementary: verus-ic proves implementation-level properties a TLA+ model cannot speak about |
| Verus ecosystem: `verus`, `vstd`, `cargo-verus`, `verusfmt`, `verus-lint`, `verus-analyzer`, `verus-playground` | The verifier, standard library and developer tooling | Prerequisites, not competitors; we depend on the pinned release |
| `cargo-verus-mutants` (0.3.2, uw-syfi/verus-mutants) | Mutation analysis for Verus Cargo projects; automatic and domain mutants | Tooling to **reuse** for the mutation-control requirement. Note: supports Verus 0.2026.07.18 and 0.2026.08.30 only, so the pinned 0.2026.10.18 needs an adapter check |
| `verus-spec-check` (verus-lang) | Tools for testing soundness/completeness of Verus specifications | Adjacent quality gate; evaluate for spec-strength work instead of building one |
| `verified-memory-allocator`, `verified-ironkv`, `verified-node-replication`, `semi-persistent-containers-verus`, `the-q`, `cordis-verus` | Verus-verified systems libraries published in the ecosystem | Not IC-specific; proof of the publishing pattern, not of IC stable memory |
| IC storage crates: `ic-stable-structures`, `ic-stable-memory`, `ic-memory`, `stable-fs`, `ic-sqlite-vfs` | Runtime stable-memory collections and filesystems | Unverified implementations; this is exactly the layer verus-ic targets |
| IC "verification" crates/repos: `ic-certificate-verification`, `ic-response-verification`, `Psychedelic/cover`, `CycleOperators/BalanceCheckerVerification` | Certificate/attestation/wasm-hash checking (cryptographic or build-provenance verification) | Different meaning of "verification"; no proofs about program behaviour. A search-name collision only |
| Wasm formal work: `secure-foundations/vWasm`, `wasm-verify`, `WasmCert`-style projects | Verified Wasm compilers, semantics and validators | Adjacent platform-level work; does not model IC stable memory or canister boundaries |
| Creusot ecosystem (`creusot`, `creusot-std`) and creusot-ic (an earlier, unpublished prototype) | Deductive verifier for safe Rust; the predecessor PoC | Creusot rejects unsafe and async code, so it cannot own this layer; frozen baseline for trusted-site comparison |
| Aeneas/Charon, hax, Kani, Prusti, Flux | Other Rust verification approaches (translation to proof assistants, model checking, refinement types) | Different technique; no IC-specific reusable artifact found |

## Consequence for the charter

- The niche is real but narrow: the differentiation is **implementation-level, reusable, with an
  explicit trust ledger and a handler boundary**, not "formal methods for IC" in general.
- Reuse instead of build: mutation controls (`cargo-verus-mutants`), spec checks
  (`verus-spec-check`), formatting/linting (`verusfmt`, `verus-lint`).
- Name risk is low today, but crates.io names are first-come: decide whether to publish an early
  version to hold `verus-ic`.
- Prior art must be re-checked before the first public release, not only at charter time.
