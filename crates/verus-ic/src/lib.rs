//! Verus-verified, reusable primitives for Internet Computer stable memory and canister
//! boundaries.
//!
//! The crate has two build modes:
//!
//! - **Default** (`cargo build`): specification and proof code is erased by [`verus_ic_stub`],
//!   so no Verus toolchain and no `vstd` are needed. The executable code is the same code the
//!   proofs are about.
//! - **Verification** (`--features verus` with the pinned Verus release): the real macros from
//!   `vstd` are used and `cargo verus verify` checks every contract.
//!
//! Current status: gates 1–3 of plan 0001. `page_bytes` and the Stable64 byte model are proved;
//! [`gateway`] proves one unsafe byte-copy helper with no trusted declarations; [`bridge`] holds the
//! trusted `ic0` boundary.

pub mod bridge;
pub mod client;
#[cfg(feature = "verus")]
pub mod gateway;
pub mod stable64;
#[cfg(feature = "verus")]
pub mod token;

/// Serializes host tests that share the process-wide native stable-memory backend.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) mod native_test_lock {
    use std::sync::Mutex;

    pub(crate) static LOCK: Mutex<()> = Mutex::new(());
}
