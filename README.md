# verus-ic

**Verus-verified, reusable primitives for Internet Computer stable memory and canister boundaries.**

Status: **gates 1–4.** The workspace and the no-Verus build path exist; wasm-target verification
works; the Stable64 byte model and its frame/round-trip lemmas are proved natively and for wasm; an
unsafe byte-copy helper is proved with zero trusted declarations; a verified async entry point has a
proved total contract while the thin `#[ic_cdk::update]` wrapper is isolated in an unverified crate.
The `ic0` bindings are trusted (see `docs/trust-ledger.md`) and not yet linked to the model.
Plan 0001 is complete: mutation controls pass for the covered clauses and the claim decision is
recorded in `docs/evidence/2026-11-09-four-gates.md`. No tag is cut yet; Stable64 v1 (token-linked
memory plus runtime fixture) is in progress, designed in
[docs/design/stable64-v1.md](docs/design/stable64-v1.md) and tracked by plan 0002. The token API
exists (`--features verus`); one PocketIC fixture now exercises write/read/grow and a same-image
upgrade against the release canister (it found and fixed a grow-semantics defect), the mutation
matrix covers the model and client clauses, and a post-defect proof audit re-checked every claim
(see `docs/evidence/2026-11-09-proof-audit.md`). The consumer guide, claim update and tag decision
remain. Repository:
`github.com/perforate-org/verus-ic` (private first). License: MIT OR Apache-2.0. The
definition of what this crate does and what it brings is [docs/charter.md](docs/charter.md);
the first implementation slice is [plans/0001-four-gates.md](plans/0001-four-gates.md).

## What it is

One library crate, `verus-ic`, that downstream Rust canisters (Gleaph first) depend on to get

- a proved model of IC Stable64 byte transitions (`size`, `grow`, `read`, `write`),
- named, contract-carrying bridges to `ic0` / `ic-stable-structures` instead of bare FFI,
- proved safe wrappers that replace hand-written `unsafe` byte handling,
- a canister-handler boundary where a sync verified core is wrapped by a thin, explicitly
  trusted async `#[ic_cdk::update]` / `query` handler,
- a machine-readable trust ledger (`trusted.json`) that downstream ADRs and reviews can cite.

Small companion crates exist only where build requirements differ: a macros crate, proof and
runtime fixtures, and one example canister.

## What it is not

Not a verifier, not a canister framework, not a runtime, not a replacement for tests or PocketIC,
and not a proof of `ic-stable-structures`, `ic0`, the IC implementation, or any async executor.
Those stay named trust, with a card and a test each.

## Distribution

GitHub first, in the `perforate-org` organization (private while the API is unstable, public when
the first consumer pins it). `crates.io` publication is deferred; no placeholder release is made.
The name `verus-ic` was unclaimed on 2026-11-09. License: MIT OR Apache-2.0
([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). Release and
docs.rs builds must succeed without `vstd`, so the crate stays attribute-style with stub macros and
an optional `verus` feature.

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
- **`~/dev/creusot-ic`**: predecessor by intent, frozen. Its trusted-site counts (gateway 5+3,
  map facade 6) are the comparison baseline, not a dependency.
- **Verus**: an external pinned release, not a fork.

## Build and verify

```sh
# Ordinary build: stub macros erase specification and proof code; no Verus toolchain, no vstd.
cargo build -p verus-ic

# Proof replay with the pinned Verus release (plan 0001 gates the claims).
bash scripts/setup-verus-stack.sh
bash scripts/verus-0.2026.10.18 cargo verus verify -p verification-fixture --features verus
```

## Layout

```
crates/verus-ic/            the library consumers depend on (default build needs no vstd)
crates/verus-ic-stub/       no-op macros for the default build
fixtures/verification/      cross-crate proof fixture (internal)
fixtures/runtime/           PocketIC tests against hash-bound wasm (later)
examples/                   one runnable consumer (later)
docs/                       charter, prior art, use cases, trust-ledger schema, evidence
plans/                      project plans (gitignored locally)
.tools/                     pinned Verus stack (ignored)
verif/                      generated proof output (ignored)
```
