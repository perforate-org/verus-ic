//! Example canister: thin `#[ic_cdk::update]` handlers over the verified logic crate.
//!
//! This crate is deliberately **not** Verus-verified: the generated export wrappers decode Candid
//! and contain panic paths that Verus cannot discharge. The contracts they rely on live on
//! `verus-ic-example-update`.

/// Thin async handler: awaits the verified async entry point and adds no logic.
#[ic_cdk::update]
pub async fn add_one(x: u64) -> Option<u64> {
    verus_ic_example_update::add_one_async(x).await
}

/// Thin synchronous handler over the same verified logic.
#[ic_cdk::update]
pub fn add_one_checked(x: u64) -> Option<u64> {
    verus_ic_example_update::add_one_checked(x)
}
