# Four-gate evidence record and claim decision (2026-11-09)

Anchor timestamp: 2026-11-09 10:45:00 UTC+0900
Scope: integrates the four gate receipts of plan 0001 and states exactly what this tag-less checkpoint
claims. It does not add new measurements.

## Gates

| Gate | Question | Result | Receipt |
| --- | --- | --- | --- |
| 1 | Can the pinned Verus verify `wasm32-unknown-unknown` code, or are claims native-only? | **Pass.** A `cfg(target_arch = "wasm32")` discriminator is honored during verification; cold isolated-target run proves `verus-ic` for wasm. | `2026-11-09-gate-wasm.md` |
| 2 | Can the Stable64 byte model be proved, and can `ic0` be bound behind a named boundary? | **Pass at model level.** `Mem`/`valid`/`size`/`read`/`write`/`grow` plus ten lemmas verify; four `ic0` bridges are trust-carded. Model-to-canister-state link is a named gap. | `2026-11-09-gate-stable64.md` |
| 3 | Can Verus prove the unsafe pointer glue Creusot had to trust, and at what trusted-site cost? | **Pass for the byte-copy class.** `copy_bytes<const N>` over `PointsTo` permissions verifies with zero verifier trust annotations. | `2026-11-09-gate-unsafe-gateway.md` |
| 4 | Can the handler boundary be a thin trusted wrapper over verified logic, and can the async entry point carry a proved contract? | **Pass.** Sync and async contracts verify (`2 verified`); the `#[ic_cdk::update]` wrapper is isolated in an unverified crate because its generated panic paths cannot be discharged; the wasm artifact exports both updates. | `2026-11-09-gate-async-handler.md` |
| Mutation | Does every covered contract clause reject a targeted mutant? | **Pass for the covered clauses**; see `2026-11-09-mutation-controls.md`. | `2026-11-09-mutation-controls.md` |

Measured (warm) verification counts: `verus-ic` 13 verified, example logic 2 verified, fixture 3
verified, `vstd` 2060 (dependency, each run); native and wasm targets both green; default builds
compile without `vstd`.

## What is claimed

- The Stable64 **model** is proved for all inputs under its TCB: range checks, write frame and
  read-back, grow prefix preservation and zero-fill, capacity rejection.
- The **unsafe byte-copy helper** is proved; pointer glue in that class needs no trusted
  declaration.
- The **async entry point** carries a total, proved contract; the generated Candid wrapper is
  isolated and named.
- Claims are **per target**: native and wasm-target proofs were both executed; the wasm path is
  proved on wasm `cfg` code, not projected from native.
- Every assumption is listed in `docs/trust-ledger.md`; the `ic0` boundary and the handler crate
  stay trusted-and-not-yet-runtime-tested.

## What is not claimed

- The bridge is **not machine-linked** to the model: no ghost memory token exists, so client proofs
  speak about a `Mem` value, not the canister's live stable memory.
- No runtime conformance: no PocketIC fixture has executed the bridge or the handlers.
- No proof of `ic-stable-structures`, `ic0`, the IC implementation, Candid decoding, the async
  executor, or Wasm memory/trap semantics.
- The scoped gateway state machine, map facade, upgrade/epoch properties are not built.
- No crates.io release and no tag: the API is not yet a usable stable-memory layer.

## Claim decision

The gate checkpoint passes. `verus-ic` continues as a research asset, not yet a consumable library:
the next milestone is Stable64 v1, which must close the model-to-state gap with a ghost memory token,
add a runtime fixture, and only then justify a `v0.1.0` tag and a first consumer pin.
