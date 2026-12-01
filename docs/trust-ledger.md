# Trust ledger

Every claim this project makes rests on the sites below. A site is either **proved** (checked by
Verus for all inputs under this ledger), **trusted-and-tested** (assumed, with a test that exercises
the assumption), or **assumed** (listed here with no test yet — the project must not describe such
a site as tested).

Status: gate 2. The four `ic0` bindings are trusted and **not yet machine-linked** to the Stable64
model; the runtime fixture that exercises them is not written yet, so their test column says
"planned". The model itself is proved (`verus-ic` 12 verified items at release
`0.2026.10.18.7d82994`).

| Site | Assumption | What depends on it | Test |
| --- | --- | --- | --- |
| `bridge::stable64_size` | Returns the current 64 KiB page count, per the IC interface specification. | `stable64::size`; every `valid` precondition. | Planned runtime fixture (PocketIC). |
| `bridge::stable64_grow` | Normal return grows to `new_pages`, appends zeroed pages and returns the previous count; the IC runtime's `-1` failure is turned into an abort by the `ic0` safe wrapper, so only normal returns are modelled. | `stable64::grow` success branch and `valid` preservation. | Planned runtime fixture. |
| `bridge::stable64_read` | In-bounds normal return copies exactly `dst.len()` bytes into `dst` and leaves stable memory unchanged; out-of-bounds calls trap (outside the model's normal-return claim). | `stable64::read`. | Planned runtime fixture. |
| `bridge::stable64_write` | In-bounds normal return replaces exactly `data.len()` bytes at `offset` and leaves every other byte unchanged; out-of-bounds calls trap. | `stable64::write`, and therefore every model frame/round-trip lemma. | Planned runtime fixture. |
| Pinned toolchain (`verus-ic` CI, release `0.2026.10.18.7d82994`) | Verus, its pinned rustc 1.99.1, Z3, and `vstd` 0.0.0-2026-10-18-0147 check what the project claims. | Every proved item. | Proof replay in CI; wasm-target discriminator re-run on upgrades (`docs/upgrade-checklist.md`). |
| `ic0` 1.2.0 | The safe wrappers around the IC system API have the signatures and normal-return behaviour used by the bridge. | The bridge bodies on `wasm32`. | Planned runtime fixture. |
| `verus-ic-example-canister` handlers | `#[ic_cdk::update]` wrappers only decode Candid, poll the future and return the value; the generated export wrappers contain panic paths that Verus cannot discharge, so they stay unverified by design. | The canister's exported behaviour; the verified logic contract is on the other side of the call. | Wasm build plus `ic-wasm info` export inspection (2026-11-09); PocketIC runtime test planned. |

## Known gap (gate 2)

The bridge and the model are connected only by this ledger, not by a machine-checked ghost memory
token. Stable64 v1 must introduce that token (a tracked permission over the canister's stable
memory) so that a client's proof can speak about the real memory rather than a `Mem` value.

## Gate 3 result (2026-11-09)

The unsafe byte-copy helper `gateway::copy_bytes` is **proved** (native and wasm, `13 verified,
0 errors`) and carries **no** verifier trust annotation. Consequently the ledger's only trusted
sites remain the four `ic0` bridge cards above plus the pinned toolchain; the pointer glue that
Creusot could not verify is no longer trusted. This is a class result for one fixed-size block
copy, not a proved full gateway.

## Stable64 v1 token (2026-11-09; guard form since 2026-11-23)

| Site | Assumption | What depends on it | Test |
| --- | --- | --- | --- |
| `token::StableMemory::open` | The guard's view (`mem@`) is exactly the live stable memory and satisfies `valid`, which the guard carries as its type invariant; the trusted effects (`read`, `write`, `grow`) keep it because each model transition preserves `valid` (`write_preserves_len`, `grow_to_valid`). Content is deliberately opaque at open time. Holds only because at most one guard is live (next row). | Every guard client's `valid` precondition and every frame/read-back claim. | Host backend semantics tested (`bridge` tests); the PocketIC runtime fixture opens a guard through the verified driver. |
| Single live guard (`open` and `impl Drop for StableMemory`, 2026-11-23) | `open` traps when a guard is already live; the guard's `Drop` (`#[verifier::external]`) releases it. The token is a private field, so it never outlives its guard. The live flag is canister heap state: kept between messages, rolled back by a trapped message, reset by upgrade or reinstall. Before this, two `token::open` calls verified a false read-back (`docs/evidence/2026-11-23-single-live-token.md`). | `open`'s mirror assumption, and therefore every guard client. | Host tests `second_token_traps_until_release` and `plain_mutations_trap_while_token_is_live` cover the flag; `Drop` runs in every build and is exercised by host tests through the guard; not exercised by PocketIC. |
| `u32` slices (`StableMemory::read_u32s_raw` / `write_u32s_raw`, `bridge::imp::{read_u32s, write_u32s}`, 2026-12-01) | The bytes of a `[u32]` slice are each element's little-endian bytes, so reading `4n` bytes into the slice's memory sets element `t` to `le_u32` of bytes `4(i+t)..`, and writing the slice's memory writes `le_bytes(src)`. Holds on little-endian targets (wasm32, x86-64, aarch64); other targets fail to compile. The unsafe byte view covers exactly the borrowed slice. | `read_u32s_into`, `write_u32s` and every client that moves `u32` runs. | Host test `u32_slices_are_little_endian_bytes` (byte image and a misaligned read); the verified wrappers are covered by mutants. |
| Host native backend (`imp` on non-wasm) | The `Mutex<Vec<u8>>` backend implements the four normal-return contracts (size, in-bounds read/write, zero-fill delta growth). | Host proofs of guard clients and host tests. | 9 host tests (7 on 2026-11-09, 2 added 2026-11-23), trusted-and-tested; the delta-growth defect was found and fixed by the PocketIC fixture. |
| `StableMemory::grow` resource assumption | A grow request satisfying the preconditions is granted by the IC and appends zeroed pages; the request is a page delta, matching `ic0.stable64_grow`. A refusal (`u64::MAX`) traps instead of continuing. | Grow clients and later layout code. | PocketIC fixture observed growth from 1 to 2 pages (2026-11-09); refusal handling is code-inspected, not exercised by the fixture; resource exhaustion stays outside the contract. |
| Single page-size source | The model owns `PAGE_BYTES = 65536`; the bridge imports it (the proof audit removed the duplicate constant). | Every size, bound and zero-fill computation on both targets. | Reviewed and rebuilt after the audit; no second constant remains. |
| Token freshness | No code mutates stable memory outside the guard while a guard is held; otherwise proofs stay true but the view is stale. This crate's plain `stable64_write` and `stable64_grow` trap while a guard is live (2026-11-23); other stable-memory libraries and raw `ic0` calls are not checked. | `open` and all clients. | Plain-bridge part: host test `plain_mutations_trap_while_token_is_live`. Other writers: advisory rule in the consumer guide. |
