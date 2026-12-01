# verus-ic

**Verus-verified, reusable primitives for Internet Computer stable memory and canister boundaries.**

Status: **Stable64 v1, checkpoint tag `v0.1.0`.** One source builds with plain `cargo` and verifies
with the pinned Verus release on native and `wasm32-unknown-unknown`: the Stable64 model, the
`StableMemory` guard (byte, `u32` and zero-copy `u32` slice access) and its clients are proved (`verus-ic` 26,
fixtures 5 + 2 verified, 0 errors per target). A trusted `ic0`/host bridge carries named trust
cards, a PocketIC fixture runs the verified driver through write/read/grow and an upgrade, and a
mutation matrix (15 of 15 rejected) checks that the proved clauses constrain something. Read the
[consumer guide](docs/consumer-guide.md) and the claim records in [docs/evidence](docs/evidence)
before depending on it. The API is experimental and crates.io publication is deferred.

What the crate does and brings is defined in [docs/charter.md](docs/charter.md); Stable64 v1 is
designed in [docs/design/stable64-v1.md](docs/design/stable64-v1.md).

## What it is

One library crate, `verus-ic`, that downstream Rust canisters (Gleaph first) depend on to get

- a proved model of IC Stable64 byte transitions (`size`, `grow`, `read`, `write`),
- named, contract-carrying bridges to `ic0` / `ic-stable-structures` instead of bare FFI,
- proved safe wrappers that replace hand-written `unsafe` byte handling,
- a canister-handler boundary where a sync verified core is wrapped by a thin, explicitly
  trusted async `#[ic_cdk::update]` / `query` handler,
- a trust ledger ([docs/trust-ledger.md](docs/trust-ledger.md)) that downstream ADRs and reviews
  can cite; a machine-readable `trusted.json` is planned.

Companion crates exist only where build requirements differ: proof and runtime fixtures, and one
example canister.

## What it is not

Not a verifier, not a canister framework, not a runtime, not a replacement for tests or PocketIC,
and not a proof of `ic-stable-structures`, `ic0`, the IC implementation, or any async executor.
Those stay named trust, with a card and a test each.

## Distribution

Public on GitHub in the `perforate-org` organization; consume it by git tag. `crates.io`
publication is deferred; no placeholder release is made. License: MIT OR Apache-2.0
([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). Release builds
compile `vstd`'s macros, which keep executable code and erase specifications and ghost state, so
one source serves the canister and the verifier (`docs/evidence/2026-12-01-single-source.md`).

## Use cases

[What a user can do with verus-ic](docs/use-cases.md): use proved primitives without Verus,
reference the specs from their own proofs, or cite the trust ledger in review.

## Prior art

[docs/prior-art.md](docs/prior-art.md): no existing Verus-verified IC stable-memory crate; the
closest work is DFINITY's TLA+/Tamarin protocol models and Verus's verified systems libraries.
Reuse `cargo-verus-mutants`, `verus-spec-check`, `verusfmt` and `verus-lint` instead of rebuilding
tooling.

## Relationship to other projects

- **Gleaph**: consumes this crate as an implementation-level verification asset, per
  `design/adr/0104-verus-owns-implementation-proofs.md` in the Gleaph repository. It is not a
  Gleaph subproject and does not depend on Gleaph code.
- **creusot-ic**: an earlier, unpublished Creusot prototype; predecessor by intent, frozen. Its trusted-site counts (gateway 5+3,
  map facade 6) are the comparison baseline, not a dependency.
- **Verus**: an external pinned release, not a fork.

## Build and verify

```sh
# Ordinary build: vstd's macros erase specifications and ghost state; no Verus toolchain needed.
cargo build -p verus-ic

# Proof replay with the pinned Verus release.
bash scripts/setup-verus-stack.sh
bash scripts/verus-0.2026.10.18 cargo verus verify --workspace
```

## Layout

```
crates/verus-ic/            the library consumers depend on
fixtures/verification/      cross-crate proof fixture (internal)
fixtures/runtime/           PocketIC test against the runtime fixture canister
fixtures/runtime-canister/  the canister that test installs
examples/                   verified handler logic and its canister wrapper
docs/                       charter, prior art, use cases, trust ledger, design, evidence
.tools/                     optional per-checkout Verus stack (ignored; default is the shared cache)
verif/                      generated proof output (ignored)
```
