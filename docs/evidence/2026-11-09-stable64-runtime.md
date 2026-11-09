# Stable64 v1: runtime fixture, conformance defect, mutation matrix (2026-11-09)

Anchor timestamp: 2026-11-09 11:35:00 UTC+0900
Scope: plan 0002 steps 5–7 — dual-interface mirror, host tests, PocketIC runtime fixture, mutation
matrix extension. Steps 8–9 (consumer guide, claim, tag) remain.

## Dual-interface mirror

The verified driver `token::write_read_on_page_zero` exists only with `--features verus`. Release
builds — including the runtime canister — call `client::write_read_on_page_zero`, which runs the
same algorithm through the token-free bridge. Both call the same `imp` effect layer; host tests keep
the two behaviours aligned and the canister handlers stay thin (`roundtrip`, `pages`, `grow_to`).

## Runtime fixture

`fixtures/runtime-canister` is the canister under test. `fixtures/runtime` holds the PocketIC test
and a build script that uses an existing `POCKET_IC_BIN` when it reports `pocket-ic-server 15.0.0`,
otherwise downloads the matching release binary into a git-ignored directory.

One serial test, `roundtrip_growth_and_upgrade_keep_stable_memory`:

- one `PocketIc`, one canister, one `install_canister`, one same-image `upgrade_canister`;
- `roundtrip([1,2,3,4])` returns `[1,2,3,4]` (driver grows empty memory to one page, writes and reads
  back through the real `ic0` path);
- `pages()` is at least 1 after the driver;
- `grow_to(2)` makes `pages()` equal 2;
- `read_at(0, 4)` returns `[1,2,3,4]` (the bytes written before the upgrade);
- after the upgrade with the same image, `pages()` is still 2 and `read_at(0, 4)` still returns
  `[1,2,3,4]` **without rewriting**, so written content persisted across the upgrade; `roundtrip`
  then still round-trips.

Artifact: `target/wasm32-unknown-unknown/release/verus_ic_runtime_canister.wasm`, 614,001 bytes,
SHA-256 `aceb56c9cfc4dc94da82d192fcfdaff8b9cf057e6405e0b383b235bb7649c3f9`, exports
`canister_query pages`, `canister_update grow_to`, `canister_update roundtrip` and
`canister_update read_at` (added by the proof audit).

## Conformance defect found by the fixture

The first run failed at `pages() == 2` after `grow_to(2)`: it observed **3**. Cause: the IC system
API `ic0.stable64_grow(additional_pages)` takes a **delta**, while the host backend and the token
contract treated it as an absolute page count. Both were therefore wrong together, and no proof
could notice because the effect bodies are `external_body`.

Fix (one semantic owner: the bridge): the bridge and token `grow` now use the delta form; the model
still expresses absolute growth through `grow_to`, and the verified driver computes
`delta = target - size()` from the exec observation. Host backend, plain client, token driver and the
canister handler were updated together; the fixture then passed.

This is the first behavioural divergence detected by runtime conformance rather than by proof: a
model-level proof cannot catch a wrong assumption shared by the model and its trusted effect body.

## Mutation matrix (extended)

`scripts/mutation-controls.py` now runs 8 mutants; all were rejected, baseline green before and after:

| mutant | target | result | first error |
| --- | --- | --- | --- |
| page-bytes-wrong-constant | model `page_bytes` | REJECTED | postcondition not satisfied |
| stable64-write-drops-data | model `write` lemma path | REJECTED | postcondition not satisfied |
| gateway-writes-zeros | `gateway::copy_bytes` | REJECTED | postcondition not satisfied |
| add-one-always-some | example `add_one_checked` | REJECTED | arithmetic overflow |
| grow-to-drops-zero-fill | `grow_to` zero-fill | REJECTED | postcondition not satisfied |
| write-then-read-wrong-offset | `write_then_read` read | REJECTED | precondition not satisfied |
| driver-skips-growth | driver growth delta | REJECTED | precondition not satisfied |
| async-returns-input | example async entry point | REJECTED | postcondition not satisfied |

Scope note: the four bridge effects and `token::open` are `external_body`, so no mutation of their
bodies can be rejected by verification — they are trusted-and-tested instead (host tests for the
backend, the PocketIC fixture for the wasm path). The matrix covers the proved model and client
clauses.

## Checks

| Check | Result |
| --- | --- |
| `cargo verus verify -p verification-fixture --features verus` (native) | 16 + 4 verified, 0 errors |
| same with `--target wasm32-unknown-unknown` | 16 + 4 verified, 0 errors |
| `cargo test -p verus-ic --lib` | 7 passed |
| `cargo test -p verus-ic-runtime --test pocket_ic -- --test-threads=1` | 1 passed (2.58 s after build) |
| `cargo check --workspace`, fmt, scoped clippy | pass |
| `python3 scripts/mutation-controls.py` | 8/8 rejected, restore green |

## Remaining (plan 0002 steps 8–9)

- Consumer guide and claim wording update; trust ledger and charter refresh.
- Tag decision (`v0.1.0`) only if the checks stay green; crates.io publication stays deferred.
