# Stable64 v1 design

Status: frozen for plan 0002 (2026-11-09). Implementation evidence: plan 0002 steps and the dated
`docs/evidence/` record. This document decides the token API; it does not claim the proofs yet.

## Goal

Make the proved Stable64 model usable by a verified canister client: one linear ghost token stands
for the canister's stable memory, the trusted `ic0` bridge updates it, and clients get proved frame,
read-back, growth and size guarantees over memory whose initial content is unknown.

## Requirements

1. No global ghost state (Verus has none): stable memory must be represented by a value.
2. Linear ownership: no code path may duplicate or lose the representation of stable memory.
3. Unknown initial content: reading the whole 64 KiB × pages memory at open time is not acceptable,
   and an upgrade restarts the canister, so content must be opaque at acquisition.
4. Target honesty: proofs must be about the code that runs on `wasm32`, while host tests exercise a
   different effectful backend.
5. Consumer honesty: ordinary `cargo build` users must not need `vstd`, Verus, or tokens.

## Mechanism evidence

Out of tree, on release `0.2026.10.18.7d82994`:

- An attribute-style `#[verus_verify(external_body)]` function with
  `#[verus_spec(with Tracked(t): Tracked<&mut u64> requires ... ensures ...)]` carries a tracked
  parameter contract, and an attribute-style verified caller threads the token with `proof_decl!`
  and `proof_with!`: `1 verified, 0 errors`.
- The *returned-token* form (`with -> Tracked(t): ...`) is not usable from attribute-style callers
  in this release: binding the returned tracked value in an attribute-style body is rejected.

Consequence: the **token API is a `verus!` module**. (Since 2026-12-01 it is compiled in every
build; `docs/evidence/2026-12-01-single-source.md`.) Tracked
returns and `&mut Tracked<...>` parameters are ordinary Verus code there, and no attribute-style
tracked-return binding is needed. Attribute-style remains only for token-free executable functions.

## Architecture

Three layers, with one effect implementation shared by both interfaces:

| Layer | Contents | Compiled |
| --- | --- | --- |
| `stable64` (model) | `Mem`, `valid`, `size`, `read`, `write`, `grow`, lemmas | plain and verus builds; specs only under `verus` |
| `token` (v1 API) | tracked token, acquisition, bridge wrappers with contracts, proved clients | every build; ghost state erased outside verification |
| `bridge` / `imp` (effects) | plain `stable64_*` API plus one shared `imp` effect body per operation | plain and verus builds |

The `imp` functions are the single implementation of each effect (`ic0` on wasm, native backend on
the host). The token wrappers and the plain wrappers both call them, so the effect is written once
and only the interface differs.

## Token

`pub struct Mem` (model) is the token payload, carried as `Tracked<Mem>`.

Invariant `token_inv(t: Tracked<Mem>)`: `valid(t@)` and `t@.bytes` is exactly the live stable
memory's byte sequence. The second conjunct is the acquisition/effect trust card, not a proved fact.

## Acquisition

```rust
pub fn open() -> (t: Tracked<Mem>)
    ensures token_inv(t), t@.pages == spec_size();
```

`#[verifier::external_body]` on wasm: observe `stable64_size()` and build the token with that page
count and an unconstrained byte sequence of the right length. On the host: same, from the native
backend's page count.

- Trust card: the created token's bytes are the live stable memory. On upgrade the canister restarts
  and calls `open()` again; content is opaque, so no byte-level upgrade claim is made.
- Clients that need their own persisted layout must validate it themselves; v1 provides no layout
  helpers.

## Operations

All operate on `t: &mut Tracked<Mem>`; `@` denotes the token's model value and `old(...)` its
pre-state.

| Operation | Requires | Ensures |
| --- | --- | --- |
| `size(t) -> u64` | `valid(t@)` | `r == t@.pages` |
| `write(t, data: &[u8], offset)` | `valid(t@)`, `offset + data@.len() <= t@.bytes.len()` | `t@ == write(old(t)@, offset, data@).unwrap()` |
| `read(t, dst: &mut [u8], offset)` | `valid(t@)`, `offset + dst@.len() <= t@.bytes.len()` | `dst@ == read(old(t)@, offset, len).unwrap()`, `t@ == old(t)@` |
| `grow(t, additional_pages) -> u64` | `valid(t@)`, `old(t)@.pages + additional_pages <= max_pages()` | `r == old(t)@.pages`, `t@ == grow_to(old(t)@, old(t)@.pages + additional_pages).unwrap()` |

Trap and resource-exhaustion behaviour is outside these normal-return contracts. `grow` follows the
IC system API and takes a **delta** (`ic0.stable64_grow(additional_pages)`); clients that want an
absolute size compute `target - size()`, as the acceptance driver does. The model keeps the absolute
form as `grow_to`, defined in terms of `grow` so the growth rule has one encoding. `grow` assumes the IC grants the request (resource sufficiency trust card); a
`try_grow` variant is deferred.

The wasm bodies call `imp`; the tracked wrapper is `#[verifier::external_body]`, so only the
contract is checked against the effect. The same contract is the host backend's specification; host
tests check the backend against it.

## Clients to prove (v1 acceptance surface)

1. `write_then_read`: after `write`, `read` of the same range returns exactly those bytes.
2. `write_frame`: bytes outside the written range are unchanged.
3. `grow_prefix`: existing bytes survive growth.
4. `grow_zero_fill`: appended bytes are zero.
5. `size_matches_token`: `size(t) == len(t bytes) / 65536`.
6. `grow_out_of_range_rejected`: requests above `max_pages()` are rejected by the precondition, and
   the model's rejection lemma applies to the corresponding model call.

## Public API

- Plain (consumers, no Verus): `verus_ic::bridge::{stable64_size, stable64_grow, stable64_read,
  stable64_write}` — unchanged from gate 2, token-free.
- Verified: `verus_ic::token::StableMemory` and its clients, the same code in release and
  verification builds. Documented in `docs/consumer-guide.md`.
- `verus-ic` stays attribute-style at the root; the token module uses native Verus syntax.

## Failure and trust rules

- Preconditions exclude out-of-bounds and unrepresentable arguments; such calls trap or abort in the
  real canister and are outside the claim.
- No `assume` in verified code. Every new trusted site (acquisition, two effect backends, grow
  resource assumption) gets a trust card with an owner-visible assumption, dependents and test.
- A client that holds the token but bypasses `ic0` by calling the raw bridge directly is outside the
  claim; the guide states that stable memory must be reached only through the token API.

## Claim (v1 target wording)

Proved, per target (native and wasm): the model properties, the bridge contracts as assumptions,
and the clients over opaque initial content. Trusted and named: the token mirrors live memory, the
effect bodies implement their contracts (host backend tested), growth succeeds when required. Not
proved: traps, resource exhaustion, Candid, executor, Wasm semantics, `ic-stable-structures`, map
facade, upgrade layout validation.

## Deferred

`try_grow`, trap-explicit modelling, map facade, MemoryManager layout, upgrade/reopen content
proofs, token-owned async handler, crates.io publishing.

## Implementation addendum (2026-11-09)

The release forced three spelling decisions, recorded so they are not re-decided later:

- `open` returns `-> (pt: (u64, Tracked<Mem>))` and takes a unit argument. A ghost-only signature is
  inferred as proof mode and cannot be called from exec code, so the observed page count is returned
  as an exec value alongside the token.
- `Tracked(...)` patterns bind the owned payload (`Mem`); wrappers such as
  `Tracked(&mut token)` re-wrap it for the next effect call.
- Mutable-slice contracts use `old(dst)@` / `final(dst)@`; a bare `dst@` in a postcondition is
  rejected by the release's mutable-reference rules.

The acceptance driver `token::write_read_on_page_zero` is bounded to one page because it grows to at
least one page; larger clients establish their bounds from `size` and their own layout.

## Runtime conformance addendum (2026-11-09)

The PocketIC fixture caught the bridge/host divergence described in
`docs/evidence/2026-11-09-stable64-runtime.md`: the system API's grow is a delta, and the first
implementation treated it as absolute. The delta form is now the single meaning in the bridge and
token API; the absolute form exists only in the model (`grow_to`) and in the driver's computation.

## Single-live-guard addendum (2026-11-23)

Requirement 2 (no duplicated representation) was not enforced: `token::open` could be called twice,
and a verified client then proved a read-back that the runtime contradicts. The token functions are
replaced by an RAII guard, `token::StableMemory`: it holds the `Tracked<Mem>` in a private field,
exposes it as its view, and its `Drop` releases a live flag that `open` checks. A token can no longer
outlive or escape its guard, a later message simply opens a new guard, and the plain bridge's
mutators trap while a guard is live. `read` takes `&self`; `ensure_pages` (absolute target) and
`close(self)` (early release, since verified code cannot call `core::mem::drop`) are added. The
verifier cannot see the flag, so a client that opens twice still verifies; the second `open` has no
normal return, which keeps every normal-return claim true. Evidence:
`docs/evidence/2026-11-23-single-live-token.md`. The operation table above describes the
pre-guard token functions; the contracts are unchanged except that they are stated on `self@`.
