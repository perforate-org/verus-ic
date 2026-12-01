//! Verus-verified, reusable primitives for Internet Computer stable memory and canister
//! boundaries.
//!
//! One source serves both builds. An ordinary `cargo build` compiles it with `vstd`'s macros,
//! which keep the executable code and erase specifications, proofs and ghost state, so a canister
//! runs exactly the code the proofs are about. `cargo verus verify` with the pinned Verus release
//! (`scripts/verus-0.2026.10.18`) checks every contract; it needs no feature flag.
//!
//! Modules: [`stable64`] is the proved Stable64 byte model (with an aligned `u32` word view);
//! [`token`] is the verified `StableMemory` guard that clients use; [`bridge`] holds the trusted
//! `ic0` boundary and a plain API; [`gateway`] proves one unsafe byte-copy helper with no trusted
//! declarations.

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
