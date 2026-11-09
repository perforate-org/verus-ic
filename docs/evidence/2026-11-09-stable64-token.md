# Stable64 v1 token API: implementation record (2026-11-09)

Anchor timestamp: 2026-11-09 11:15:00 UTC+0900
Scope: plan 0002 steps 2–4 — token, acquisition, bridge contracts, clients, host backend.
Not yet: PocketIC runtime fixture (step 6), mutation matrix extension (step 7), consumer guide and
tag decision (steps 8–9).

## What landed

- `crates/verus-ic/src/token.rs` (`--features verus` only): `open`, `size`, `write`, `read`,
  `grow`, the client `write_then_read`, and the acceptance driver `write_read_on_page_zero`.
- `crates/verus-ic/src/stable64.rs`: `grow_to` (absolute page count) and `grow_to_valid`.
- `crates/verus-ic/src/bridge.rs`: one shared `imp` effect layer used by both the token wrappers and
  the plain API; the host backend is a `Mutex<Vec<u8>>` with a test hook, the wasm backend calls
  `ic0`.
- `fixtures/verification`: a cross-crate client that calls `token::write_read_on_page_zero` and
  checks the read-back contract at the crate boundary.

## Contracts

The token API's contracts are those frozen in `docs/design/stable64-v1.md`, with the acquisition
adjusted as described below: `open` fixes the page count from the bridge and leaves bytes opaque;
`size/write/read/grow` take `Tracked<&mut Mem>` and post-state the token through the model's
`write`/`read`/`grow_to`. All four effects are `#[verifier::external_body]`; the bodies call the
shared `imp` layer.

## Results

| Check | Result |
| --- | --- |
| `cargo verus verify -p verus-ic --features verus` (native) | `16 verified, 0 errors` |
| `cargo verus verify -p verification-fixture --features verus` (native) | `4 verified, 0 errors` |
| both commands with `--target wasm32-unknown-unknown` | `16 verified, 0 errors` and `4 verified, 0 errors` |
| `cargo check --workspace` (default features) | pass, no `vstd` |
| `cargo test -p verus-ic --lib` | 5 passed (size/grow round trip, write/read, zero-fill growth, page_bytes) |
| `cargo fmt --all -- --check`, `cargo clippy -p verus-ic --all-targets -- -D warnings` | pass |

## Mechanism findings (pinned to this release)

1. **Ghost-only signatures are inferred as proof mode.** A function returning only `Tracked<T>` is
   not callable from exec code (`cannot call function ... with mode exec`). Acquisition therefore
   returns a tuple with an exec value: `-> (pt: (u64, Tracked<Mem>))`, where the `u64` is the
   observed page count, and takes a unit argument to stay an exec function.
2. **Return syntax is a single named tuple.** `-> (r: u64, t: Tracked<Mem>)` is rejected with
   `expected -> (pattern: type)`; the accepted form is `-> (pt: (u64, Tracked<Mem>))`.
3. **One `@` unwraps `Tracked`.** `pt.1@` is the `Mem`; a second `@` is only correct when the
   wrapped value itself has a view (as `PointsTo` does in vstd).
4. **A `Tracked(...)` pattern yields the owned payload.** `let (pages, Tracked(mut token)) = open(())`
   binds `token: Mem`; `&mut *token` tricks are unnecessary, and `Tracked(&mut token)` re-wraps it
   for the next call.
5. **Mutable slices need two-state views in contracts.** `&mut [u8]` reads require `old(dst)@` /
   `final(dst)@`; a bare `dst@` in a postcondition is rejected.
6. **Proof lemmas are called inside `proof { ... }`** from exec bodies; `assert` statements are
   accepted directly.
7. The acceptance driver is bounded to one page (`data.len() <= 65536`) because it grows to at
   least one page; clients with larger data establish bounds from `size` and their own layout.

## Open items (plan 0002 steps 5–9)

- PocketIC runtime fixture and the same-image upgrade observation.
- Mutation matrix extension for the new clauses.
- Consumer guide, claim update, tag decision.
