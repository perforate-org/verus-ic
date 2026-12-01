# verus-ic

**Verus-verified, reusable primitives for Internet Computer stable memory and canister boundaries.**

Status: **Stable64 v1, checkpoint tag `v0.1.0`.** The workspace builds without Verus (plain bridge
API) and verifies with the pinned Verus release on native and `wasm32-unknown-unknown`: the Stable64
model, the token API and its clients are proved (16 + 4 verified, 0 errors per target), a trusted
`ic0`/host bridge carries named trust cards, one serial PocketIC fixture exercises write/read/grow
and same-image upgrade content persistence, and mutation controls cover the proved clauses. A
post-defect proof audit re-checked every claim after the fixture found a delta-versus-absolute grow
defect (see `docs/evidence/2026-11-09-proof-audit.md`). Read the
[consumer guide](docs/consumer-guide.md) and the
[`v0.1.0` claim](docs/evidence/2026-11-09-v1-claim.md) before depending on it; the verified driver
has not run on the IC (the plain mirror it replaced has), and crates.io publication is deferred. Repository:
`github.com/perforate-org/verus-ic` (private first). License: MIT OR Apache-2.0. Repository:
`github.com/perforate-org/verus-ic` (private first). License: MIT OR Apache-2.0. The
definition of what this crate does and what it brings is [docs/charter.md](docs/charter.md);
the four-gate foundation is [plans/0001-four-gates.md](plans/0001-four-gates.md) and Stable64 v1 is
[docs/design/stable64-v1.md](docs/design/stable64-v1.md).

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
- **`~/dev/creusot-ic`**: predecessor by intent, frozen. Its trusted-site counts (gateway 5+3,
  map facade 6) are the comparison baseline, not a dependency.
- **Verus**: an external pinned release, not a fork.

## Build and verify

```sh
# Ordinary build: vstd's macros erase specifications and ghost state; no Verus toolchain needed.
cargo build -p verus-ic

# Proof replay with the pinned Verus release (plan 0001 gates the claims).
bash scripts/setup-verus-stack.sh
bash scripts/verus-0.2026.10.18 cargo verus verify --workspace
```

## Layout

```
crates/verus-ic/            the library consumers depend on
fixtures/verification/      cross-crate proof fixture (internal)
fixtures/runtime/           PocketIC tests against hash-bound wasm (later)
examples/                   one runnable consumer (later)
docs/                       charter, prior art, use cases, trust-ledger schema, evidence
plans/                      project plans (gitignored locally)
.tools/                     optional per-checkout Verus stack (ignored; default is the shared cache)
verif/                      generated proof output (ignored)
```
