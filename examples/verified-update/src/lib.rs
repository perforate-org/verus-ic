//! Gate 4 example: verified logic for a canister handler.
//!
//! The contract lives on this crate, including on the async entry point. The `#[ic_cdk::update]`
//! wrapper lives in the separate, unverified `verus-ic-example-canister` crate: the generated
//! export wrapper decodes Candid and contains panic paths that Verus cannot discharge, so it stays
//! outside the proof and is a named trusted boundary (`docs/trust-ledger.md`).

// Macro imports are per-module: real Verus macros under the `verus` feature, no-op stubs otherwise.
#[cfg(not(feature = "verus"))]
#[allow(unused_imports)]
use verus_ic_stub::*;
#[cfg(feature = "verus")]
#[allow(unused_imports)]
use vstd::prelude::*;

/// Checked increment with a total contract.
#[verus_spec(r =>
    ensures
        x == u64::MAX ==> r is None,
        x < u64::MAX  ==> (r matches Some(v) && v as int == x as int + 1),
)]
pub fn add_one_checked(x: u64) -> Option<u64> {
    if x == u64::MAX {
        None
    } else {
        Some(x + 1)
    }
}

/// The async entry point the handler awaits. Its contract is proved on this crate; no Candid or
/// runtime code is involved here.
#[verus_spec(r =>
    ensures
        x == u64::MAX ==> r is None,
        x < u64::MAX  ==> (r matches Some(v) && v as int == x as int + 1),
)]
pub async fn add_one_async(x: u64) -> Option<u64> {
    add_one_checked(x)
}
