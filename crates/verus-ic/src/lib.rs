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
//! Current status: skeleton. Only [`stable64`] exists, with one proved arithmetic primitive.

pub mod bridge;
pub mod stable64;
