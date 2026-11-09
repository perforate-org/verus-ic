# Gate 4: verified logic, thin async handler (2026-11-09)

Anchor timestamp: 2026-11-09 10:30:00 UTC+0900
Question: can a canister handler be built as a thin trusted wrapper over verified logic, and can the
async entry point itself carry a proved contract?

## Structure

- `examples/verified-update` — **verified** (`[package.metadata.verus] verify = true`):
  `add_one_checked(x: u64) -> Option<u64>` (sync core) and `add_one_async(x: u64) -> Option<u64>`
  (async entry point). Both carry the same total contract: `x == u64::MAX ==> None`,
  `x < u64::MAX ==> Some(x + 1)`.
- `examples/verified-update-canister` — **deliberately unverified**: two `#[ic_cdk::update]`
  handlers (`add_one` async, `add_one_checked` sync) that only call the verified crate.

## Results

| Check | Result |
| --- | --- |
| `cargo verus verify -p verus-ic-example-update --features verus` (native) | `2 verified, 0 errors` — the sync **and async** contracts are proved |
| `... --target wasm32-unknown-unknown` | `2 verified, 0 errors` |
| `cargo build -p verus-ic-example-canister --target wasm32-unknown-unknown --release` | 564,138-byte wasm artifact |
| `ic-wasm info` exports | `canister_update add_one`, `canister_update add_one_checked` |
| `ic-wasm info` imports | IC0 system API among others (`msg_reply`, `trap`, `msg_arg_data_size`, ...) |
| `cargo check --workspace`, `cargo test -p verus-ic` | pass / 2 passed |

The async entry point's contract is checked: `requires` at future creation, `ensures` when the
future is awaited. It makes no claim that the future completes, and the handler keeps that property
outside the proof.

## Negative experiment: contract on a handler inside the ic-cdk crate

Annotating the `#[ic_cdk::update]` async handler itself with the same contract failed:

```
error: precondition not satisfied
   --> examples/verified-update/src/lib.rs:31:1
 31 | #[ic_cdk::update]
    | ^^^^^^^^^^^^^^^^^
   ::: vstd-.../std_specs/core.rs:195:9
195 |         false,
    |         ----- failed precondition
verification results:: 2 verified, 1 errors
```

The `false` precondition is vstd's model of `core::panicking::panic`. The macro-generated export
wrapper decodes Candid and contains panic paths that Verus cannot discharge, so once a contract is
attached it tries to verify generated code and fails. A handler contract with a real precondition
(`x < u64::MAX`) failed for the same reason.

**Consequence:** the generated wrapper must live in an unverified crate; contracts belong to the
verified logic crate (sync and async), and the wrapper is a named trusted boundary.

## Trusted boundary

`verus-ic-example-canister` (Candid decoding, future polling, IC runtime, panic paths) is added to
`docs/trust-ledger.md`. The wasm build and export inspection are its current evidence; a PocketIC
runtime test is planned.

## Not run

- PocketIC runtime execution of the example (planned with the runtime fixture).
- Any proof about Candid decoding or the async executor.

## Decision

Gate 4 passes: the async entry point carries a proved, total contract; the thin `#[ic_cdk::update]`
wrapper is isolated in an unverified crate, builds to wasm, and exports exactly the intended two
update methods. Mutation controls are the remaining plan item.
