# Proof audit after the grow-semantics defect (2026-11-09)

Anchor timestamp: 2026-11-09 11:45:00 UTC+0900
Trigger: the PocketIC fixture found that `ic0.stable64_grow` takes a page **delta** while the bridge,
host backend and token contract treated it as an **absolute** size. Proofs were valid relative to
their contracts, but the contracts were wrong about the system. This audit re-checks every claim and
trusted site under that lesson.

## Method

1. Re-derive the dependency of each claim on a trusted site (`external_body`, `ic0`, vstd raw
   pointers, acquisition, host backend).
2. Compare each contract with the actual `ic0` crate API and the IC specification: page size, delta
   versus absolute growth, failure representation, trap conditions, zero-fill.
3. Look for duplicated semantics (the defect's structural cause): two encodings of one rule can share
   one wrong assumption.
4. Look for hypotheses that are too strong or arbitrary (vacuous strength, artificial bounds).
5. Re-run proofs, host tests, the runtime fixture and the mutation matrix after fixes.

## Findings

| id | finding | severity | status |
| --- | --- | --- | --- |
| F1 | Grow delta/absolute confusion (the trigger) | high | fixed in `349e40c`; this audit confirmed no absolute call path remains (`imp::grow` call sites: token driver, plain client, fixture handler — all deltas) |
| F2 | `bridge::stable64_grow` doc claimed the `ic0` crate **aborts** on failure. False: `ic0` returns the old page count or `u64::MAX` (the system API's `-1`); the wrapper does not abort | high (claim accuracy) | fixed: doc states `u64::MAX`; verified token wrapper and plain driver now **trap/panic on refusal** instead of continuing with a stale token |
| F3 | `PAGE_BYTES` was defined twice — model (`65_536`) and bridge (`65_536`) — a second source of truth for the page size | medium (DRY) | fixed: bridge imports `crate::stable64::PAGE_BYTES` |
| F4 | The growth rule was encoded twice: `grow` and `grow_to` each built the zero-filled result independently | medium (DRY) | fixed: `grow_to` is now defined via `grow`; the `grow_to_valid` lemma was reproved |
| F5 | `page_bytes` was proved only for `pages < 1_000_000` while the addressable maximum is `max_pages()` (≈ 2.8e14 pages) | medium (claim strength) | fixed: precondition is `pages <= max_pages()`; proof passes |
| F6 | The upgrade-persistence claim was checked only through the page count; written bytes were rewritten after the upgrade, so content persistence was not actually observed | high (claim strength) | fixed: `read_at` endpoint added; the fixture now reads `[1,2,3,4]` before and after the upgrade without rewriting |
| F7 | Host tests share one process-wide native backend but ran in parallel; the new tests exposed cross-test interference (2 failures) | medium (test integrity) | fixed: crate-level test lock serializes backend-touching tests |
| F8 | The acquired token's "bytes are the live memory" link is still an assumption; if unverified code mutates stable memory behind the token, proofs remain true but the claim fails | high (known trust) | unchanged; card wording now names stale-token risk explicitly |
| F9 | Runtime evidence exercises the **plain mirror**, not the verified driver (the verified driver does not exist in release builds) | medium (claim calibration) | documented: equivalence is by construction plus host tests, not a proof; v1 claim must say so |
| F10 | Mutation controls cannot reject mutants inside `external_body` effect bodies | medium (coverage limit) | unchanged and stated: effects are trusted-and-tested (host + PocketIC), not mutation-checked |
| F11 | `gateway::copy_bytes`'s "trusted sites: none" is verifier-local; the TCB still includes vstd's raw-pointer model and the caller-supplied `PointsTo` permissions | low (claim calibration) | documented; no code change |

## What the audit confirms

- The model matches the IC Stable64 semantics: pages of 64 KiB, delta growth, zero-filled new pages,
  half-open in-bounds reads/writes, traps outside the contract.
- Every `external_body` contract is now checked against the real API description; the grow failure
  representation and abort policy are explicit.
- No `assume`, `admit`, `uninterp` or verifier-trust annotation was introduced; the only trust is the
  five `external_body` wrappers, the `ic0` crate, vstd's raw-pointer model and the acquisition card.

## Re-run after fixes

| Check | Result |
| --- | --- |
| native `cargo verus verify -p verification-fixture --features verus` | 16 + 4 verified, 0 errors |
| same with `--target wasm32-unknown-unknown` | 16 + 4 verified, 0 errors |
| `cargo test -p verus-ic --lib` | 7 passed (serialized backend tests) |
| PocketIC runtime test (1 `PocketIc`, 1 install, 1 upgrade, content persistence included) | 1 passed |
| `python3 scripts/mutation-controls.py` | 8/8 rejected, restore green |
| fmt / scoped clippy / `cargo check --workspace` | pass |

Artifact after the audit: 614,001 bytes, SHA-256
`aceb56c9cfc4dc94da82d192fcfdaff8b9cf057e6405e0b383b235bb7649c3f9`.

## Consequence for the v1 claim (step 8)

The claim must be: the model and the clients are proved **relative to the effect contracts**; the
effect contracts were validated against the IC API by review, host tests and one runtime fixture; the
verified driver itself has not run on the IC (the plain mirror has); byte persistence across upgrades
is now observed, but only in that one scenario; capacity, traps, Candid and the executor remain
outside.
