//! Verus-verified, reusable primitives for Internet Computer stable memory and canister
//! boundaries.
//!
//! One source serves both builds. An ordinary `cargo build` compiles it with `vstd`'s macros,
//! which keep the executable code and erase specifications, proofs and ghost state, so a canister
//! runs exactly the code the proofs are about. `cargo verus verify` with the pinned Verus release
//! (`scripts/verus-0.2026.10.18`) checks every contract; it needs no feature flag.
//!
//! Current status: gates 1–3 of plan 0001. `page_bytes` and the Stable64 byte model are proved;
//! [`gateway`] proves one unsafe byte-copy helper with no trusted declarations; [`bridge`] holds the
//! trusted `ic0` boundary.

pub mod bridge;
pub mod gateway;
pub mod stable64;
pub mod token;

/// Serializes host tests that share the process-wide native stable-memory backend.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) mod native_test_lock {
    use std::sync::Mutex;

    pub(crate) static LOCK: Mutex<()> = Mutex::new(());
}
