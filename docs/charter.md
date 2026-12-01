# verus-ic charter

Status: proposed definition, 2026-11-09. This document settles **what the project is** and
**what it delivers**; it does not claim any implementation.

## 1. One sentence

`verus-ic` is an independent Rust library that provides Verus-verified, reusable primitives,
specifications and trusted bridges for Internet Computer stable memory and canister boundaries,
so a downstream project can ship code whose critical properties are proved instead of
transcribed or assumed.

## 2. Problem it exists to solve

- Canister code's risk concentrates in stable-memory I/O, `unsafe` byte handling, and the
  async/Candid handler boundary. Tests exercise inputs; they do not prove all of them.
- The alternative in use today is a hand transcription of Rust semantics into Lean beside the
  crate. That transcription drifts: in the Gleaph repository all three Lean fixtures describe
  older source, one describes a layout that was deleted, and no gate compares model to code.
- Each project that wants proofs of `Memory`/Stable64 behaviour redoes the same model, bridge
  and trust analysis. There is no reusable, versioned artifact.
- Creusot cannot carry this layer: it rejects `unsafe` operations and async functions, which is
  exactly where the risky code sits.

## 3. What the project is

A Cargo workspace whose **primary deliverable is one library crate, `verus-ic`**. Companion
crates exist only because their build requirements differ.

| Unit | Purpose | Consumer-facing? |
| --- | --- | --- |
| `crates/verus-ic` | The library: specs, bridges, proved wrappers, trust manifest | Yes |
| `crates/verus-ic-macros` | `#[verified_update]` / `#[verified_query]` boundary macros | Yes (later) |
| `fixtures/verification` | Proof translation, mutation controls, negative controls | No |
| `fixtures/runtime` | PocketIC tests against hash-bound wasm artifacts | No |
| `examples/verified-update-canister` | One runnable consumer of the verified path | Example |

Library modules (target shape; MVP is the first three):

- `stable64` — `spec fn` model of stable memory as `(page_count, Seq<u8>)`, and the transition
  predicates for `size`, successful/failed `grow`, normal-return `read` and `write`, range
  validity, zero-fill on growth, and signed-to-unsigned `i64` interpretation per the IC spec.
- `bridge` — contract-carrying wrappers over `ic0` and the pinned `ic-stable-structures`
  `Memory` API, declared with `external_fn_specification` / `external_body`, each with a trust
  card. Consumers get documented semantics, not raw FFI.
- `primitives` — proved safe wrappers (`read_into`, `write_from`, checked growth, slice
  conversions) that replace hand-written `unsafe` and shrink the consumer's unsafe surface.
- `memory_manager` — pure physical-mapping / layout / validation helpers with proofs (deferred).
- `map` — an owned stable-map facade over the pinned SDK (deferred; creusot-ic proved a
  predecessor of this shape).

The handler boundary is deliberately narrow: a **sync verified core** carries the contract, and
a generated thin `#[ic_cdk::update]`/`query` wrapper opens the declared stable region, awaits
nothing it can avoid, and is itself a named trusted site. This is the only shape that survives
today's Verus async limitations, and it matches the shape creusot-ic already used.

## 4. What it brings (value)

For a downstream project such as Gleaph:

1. **Reusable proofs.** Stable64 byte semantics proved once, consumed by many crates, instead of
   transcribed per crate.
2. **An explicit, citable trust boundary.** Every assumed site has a trust card: the assumption,
   what breaks if it is wrong, and the test that checks it. Downstream ADRs can cite the trust
   ledger instead of rediscovering the TCB.
3. **A smaller unsafe surface.** Proved wrappers replace manual byte copying and page arithmetic
   in consumers.
4. **A handler pattern that survives the async boundary.** Contracts sit on the sync core; the
   async/Candid layer is thin, generated, labeled trusted, and tested.
5. **Consumer ergonomics.** One source serves the canister and the verifier: a normal
   `cargo build` compiles `vstd`'s macros, which keep the executable code and erase
   specifications, proofs and ghost state, so the canister runs exactly the proved code and no
   hand-written mirror exists. No Verus toolchain is needed to build; verification runs in this
   project's CI and in a consumer's optional verification job, with no feature flag.
6. **Machine-checkable evidence.** Proof inventory, mutation controls for spec strength, and the
   trust manifest — usable as a gate for agent-written changes, not only human review.
7. **Independent lifecycle.** Pinned Verus release, tags, and a proof-replay upgrade procedure
   that does not wait on a downstream repository's release cycle.

Concrete user-facing scenarios and what each user still owns are in [use-cases.md](use-cases.md).

## 5. What it does not bring (non-goals)

- Not a verifier, proof assistant, or language. It depends on a pinned Verus release.
- Not a canister framework: no service design, Candid generation, routing, cycles management, or
  timers.
- Does not prove `ic-stable-structures`, `ic0`, the IC implementation, the Wasm runtime, or any
  async executor. Those are named trust.
- Does not prove async completion, trap behaviour, resource-limit sufficiency, or Candid
  decoding.
- Wasm-target claims are permitted: gate 1 (2026-11-09) measured that the pinned release verifies
  target-specific code with `--target wasm32-unknown-unknown`. `--target` is undocumented and must
  be re-tested on every release upgrade; Wasm semantics, memory limits and `ic0` behaviour remain
  unmodelled and are guaranteed only through the later gates' bridges and tests.
- No Gleaph-specific types, specs, or policies. Gleaph consumes this crate; this crate does not
  depend on Gleaph.
- Not a crates.io product in the pre-production phase: consumers pin a git rev/tag.

## 6. Consumption contract

- **Dependency shape.** `verus-ic = { git = "<repo>", rev = "<tag>" }`, the same in release and
  verification builds; `vstd` comes with it.
- **Guarantee.** An exported primitive exposes a safe API; its contract is proved for all inputs
  under the documented TCB; every trusted site is listed in the trust ledger
  (`docs/trust-ledger.md`) with a test.
- **Labels.** Every exported item is documented as proved, trusted-and-tested, or assumed.
- **Proof replay.** `cargo verus verify` with the pinned release must pass for a tag to be
  consumable; the proof inventory is attached to the tag.
- **Distribution.** Public on GitHub under the `perforate-org` organization (public since Gleaph,
  the first consumer, pinned a tag). `crates.io` publication is deferred, with no placeholder
  release; the crate name `verus-ic` was free on 2026-11-09. Release builds and docs.rs builds must always succeed without a Verus toolchain, and the
  Verus pin belongs in package metadata (`[package.metadata.verus-ic] verus-release`), not in the
  crate's semver, because the compiled artifact does not depend on the Verus release.
- **Versioning.** Plain semver tags (`v0.y.z`); a Verus upgrade is a new release with replayed
  proofs and a trust-diff in the changelog. Pre-1.0 breaking changes are allowed with notice.
  Registry consumers are subject to a 14-day publish-age gate at the first consumer, so releases
  are spaced accordingly; git rev pins bypass that gate and are the documented exception.
- **Evidence artifacts per tag.** The trust ledger, the dated evidence records with their proof
  inventory, and the mutation matrix are committed so a consumer can cite them without running the
  toolchain. Machine-readable `trusted.json` and `proof-inventory.json` are planned.

## 7. Trust model

- TCB: Verus, its pinned Rust compiler, Z3, `vstd`, this crate's named trusted sites, and the
  consumer's handler layer.
- A trusted site without a trust card and a test is a bug in the project, not a shortcut.
- A specification clause without a recorded mutant that the verifier rejects is a candidate for
  "vacuously true", and is reported, not hidden.
- When a required property cannot be proved, it is labeled trusted and the project's claim
  shrinks; the implementation is never weakened to make a proof pass.

## 8. MVP and first slice

One vertical chain end-to-end, not a broad API: **Stable64 write/read through the bridge,
proved as a client, wrapped by the generated handler, and exercised by a PocketIC fixture.**
Gate 1 (wasm target) passed on 2026-11-09: the pinned release verifies wasm-target `cfg` code, so
the chain can be claimed per target. Gate 2 passed at model level: the Stable64 byte model and its
frame/round-trip lemmas are proved natively and for wasm, with the `ic0` bindings behind named
trust cards. The model-to-canister-state link (a ghost memory token) and runtime conformance are
still open. Gate 3 proved one unsafe byte-copy helper with zero trusted declarations; the full
scoped gateway remains Stable64 v1 work. Gate 4 passed: the async entry point carries a proved total
contract, while the generated `#[ic_cdk::update]` wrapper is isolated in an unverified crate because
its Candid/panic paths cannot be discharged. Stable64 v1 is complete as a checkpoint: the token API
threads a tracked memory token through the bridge, the host backend and the PocketIC fixture exercise
the effects (the fixture found and fixed a delta-versus-absolute growth defect), the mutation matrix
covers the proved clauses, and a post-defect proof audit re-checked every claim. The authoritative
wording is `docs/evidence/2026-11-09-v1-claim.md`; the consumer guide is `docs/consumer-guide.md`.

## 9. Success criteria

- A downstream project can pin a tag and run the proved primitive itself in its release build (no
  hand-written mirror, no Verus toolchain), and no new `unsafe` in its own code.
- Every exported primitive has: contract, proof, mutation control, trust card, and an example.
- Trusted-site count per primitive is recorded and is not worse than the creusot-ic baseline.
- CI replays proofs on the pinned release; the upgrade procedure is documented and exercised once.
- At least one downstream ADR or plan cites the trust ledger and the proof inventory.

## 10. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Verus is research-grade and changes weekly | Pin a release with a 14-day margin; upgrade by tag; keep rlimit budgets and upgrade notes |
| wasm-target verification may be unsupported | Gate 1 decides; if unsupported, claims are native-only and stated in every document |
| async support is immature | Sync verified core plus thin trusted handler; no async proof claim |
| Single-tool dependency | Frozen creusot-ic stack stays available as a comparison/retreat path for one property at a time |
| Small audience / maintenance cost | MVP is one chain; deferred modules exist only if a consumer needs them |
| SMT proof fragility | Mutation controls and a per-module rlimit budget; proofs are part of CI, not an archaeology exercise |

## 11. Relationship to Gleaph and creusot-ic

- Gleaph's ADR 0104 (Verus owns implementation proofs; Lean keeps models; Creusot not adopted)
  makes this project the shared implementation asset. Gleaph consumes it; it does not contain it.
- creusot-ic (an earlier, unpublished Creusot prototype) is frozen. Its design (byte-state transition predicates, named trusted
  bridges, sync core plus generated handler, traceability record) is the template; its proofs are
  not ported and its trusted-site counts are the comparison baseline.

## 12. Roadmap after the charter

1. Plan 0001: pinned stack, skeleton, four gates, evidence, claim precision.
2. If the gates pass: Stable64 v1 and the handler macro, with a runtime fixture.
3. Consumer onboarding: Gleaph pins a tag; a downstream ADR cites the trust manifest.
4. Deferred until a consumer needs them: MemoryManager helpers, map facade, upgrade/epoch
   properties, async or wasm proof claims.

## 13. Decisions and open items

Decided (2026-11-09):

- Hosting: GitHub organization `perforate-org`, private first, public when the first consumer
  pins it (made public 2026-12-01, with Gleaph pinning `v0.1.0`).
- License: `MIT OR Apache-2.0`; both license files are committed.
- crates.io: publication is deferred and no placeholder release is made to hold the name.
  The name `verus-ic` was unclaimed on 2026-11-09.
- Versioning: plain semver tags; the Verus pin is package metadata, not part of the version.

Still open (owner):

- First tag name (`v0.1.0` proposed). The gate checkpoint deliberately cut no tag: Stable64 v1 must
  close the model-to-state gap and add a runtime fixture first.
- Whether the macros crate ships in the MVP or after Stable64 v1.
- Whether `trusted.json` is generated by a script or maintained by hand.

## 14. Prior art

Surveyed on 2026-11-09 (GitHub repository search, crates.io search API and exact-name index,
`dfinity` and `verus-lang` organisations); details in `docs/prior-art.md`. No existing project
provides Verus-verified, reusable IC stable-memory and canister-boundary primitives, and the
`verus-ic` name is unclaimed. Closest neighbours are `dfinity/formal-models` (TLA+/Tamarin
protocol models, not Rust code) and the Verus ecosystem's verified systems libraries, which are
not IC-specific. Tooling to reuse rather than build: `cargo-verus-mutants`, `verus-spec-check`,
`verusfmt`, `verus-lint`.
