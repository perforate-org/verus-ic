# Single live guard: duplicated-token defect and fix (2026-11-23)

Scope: the verified memory API (`crate::token`), the plain bridge mutators, and the trust cards that
depend on them. This record amends the v0.1.0 claim (`2026-11-09-v1-claim.md`), which stays as
written; a new claim record and tag are still to be cut.

## Defect

`token::open` could be called any number of times, and each call returned an independent
`Tracked<Mem>` that the trust card declared to be "exactly the live stable memory". Two tokens for
one memory let a verified client prove a false fact. Probe (scratch copy of `v0.1.0`, added to
`fixtures/verification`):

```rust
let (pages, Tracked(mut a)) = verus_ic::token::open(());
let (p2, Tracked(mut b)) = verus_ic::token::open(());
if pages >= 1 && p2 >= 1 {
    verus_ic::token::write(Tracked(&mut a), &[1u8], 0);
    verus_ic::token::write(Tracked(&mut b), &[2u8], 0);
    let mut dst = [0u8; 1];
    verus_ic::token::read(Tracked(&mut a), &mut dst, 0);
    assert(dst@[0] == 1u8); // the runtime value is 2
}
```

Result: `verification results:: 5 verified, 0 errors`. This broke design requirement 2 ("no code
path may duplicate ... the representation of stable memory"), and no trust card covered it. The
`token::write_read_on_page_zero` driver opens its own token, so calling it while holding a token hit
the same hole.

## Fix

The free token functions are replaced by an RAII guard, `token::StableMemory`:

- the `Tracked<Mem>` is a private field, exposed only as the guard's view (`mem@`), so a token can
  never outlive or escape its guard;
- `bridge::imp` keeps a `TOKEN_LIVE` flag (canister heap state); `StableMemory::open` sets it and
  traps if it was already set, and `impl Drop for StableMemory` (`#[verifier::external]`) clears it;
- the plain `stable64_write` and `stable64_grow` trap while the flag is set; plain reads are
  allowed;
- operations are methods: `pages`, `read(&self, ..)`, `write`, `grow` (delta), plus the proved
  `ensure_pages` (absolute target), `write_then_read` and `close(self)`; `write_read_on_page_zero`
  opens a guard and releases it on return.

Rejected alternatives:

- a once-per-instance `open`: a token is ghost state and cannot be kept across messages, so a
  canister must re-acquire in every message;
- an explicit `close(Tracked<Mem>)` on bare tokens (an intermediate version of this change): a
  forgotten `close` bricks the verified path until upgrade, which RAII avoids.

`close(self)` exists because verified code cannot call `core::mem::drop` in this Verus release
(`error: core::mem::drop is not supported`); scope-end drops verify.

The verifier cannot see the flag, so a client that opens two guards still verifies. Its second
`open` now traps, so no execution reaches a false assertion, and every claim in this crate is a
normal-return claim.

## Results (after the fix)

| Check | Result |
| --- | --- |
| `cargo verus verify -p verification-fixture --features verus` (native) | 18 + 5 verified, 0 errors |
| same `--target wasm32-unknown-unknown` | 18 + 5 verified, 0 errors |
| scratch probe: two guards, false read-back | 6 verified, 0 errors (second `open` traps at run time) |
| scratch probe: `close`, then a new `open` and `close` | verified, 0 errors |
| scratch probe: write through a guard after `close` | rejected (`E0382: borrow of moved value`) |
| scratch probe: the consumer guide's `store_marker` sample | verified, 0 errors |
| `cargo test -p verus-ic --lib` | 9 passed (2 new: `second_token_traps_until_release`, `plain_mutations_trap_while_token_is_live`) |
| `cargo build -p verus-ic-runtime-canister --target wasm32-unknown-unknown --release` | pass |
| `python3 scripts/mutation-controls.py` | 9 mutants (new: `ensure-pages-never-grows`), 9 rejected, baseline restored |
| PocketIC fixture | not re-run (server binary not provisioned in this checkout) |

## Remaining trust

- The guard's `Drop` is trusted and compiled only under `verus`, so no host test runs it; it is
  code-inspected.
- The flag's semantics on the IC (kept between messages, rolled back on trap, reset on upgrade) is
  the IC's heap semantics, code-inspected and not exercised by PocketIC.
- Writers outside this crate (other stable-memory libraries, raw `ic0` calls) are still covered only
  by the advisory "single owner" rule.
- A leaked guard (`mem::forget`, or stored and never dropped) leaves the flag set; later `open` and
  plain mutations trap until the next upgrade or reinstall. This is safe but a liveness hazard.
