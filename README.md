# verus-ic

**Verus-verified, reusable primitives for Internet Computer stable memory and canister boundaries.**

Status: **charter and pinned toolchain.** No crate code or proof exists yet; the Verus stack is provisioned (see `docs/evidence/2026-11-09-stack-provisioning.md`). Repository:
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

## Layout (target)

```
crates/verus-ic/            the library consumers depend on (release build needs no vstd)
crates/verus-ic-macros/     handler-boundary macros (later)
fixtures/verification/      proof translation, mutation controls (internal)
fixtures/runtime/           PocketIC tests against hash-bound wasm (internal)
examples/verified-update-canister/
docs/                       charter, trust-ledger schema, consumer guide, evidence
plans/                      project plans (gitignored locally)
.tools/                     pinned Verus stack (ignored)
verif/                      generated proof output (ignored)
```
