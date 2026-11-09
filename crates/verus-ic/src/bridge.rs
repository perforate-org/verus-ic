//! Trusted bindings to the IC canister Stable64 system API.
//!
//! These functions are deliberately thin, safe wrappers over `ic0` so that executable code does
//! not call the system API directly. Their bodies are not verified: the real memory effect is
//! assumed to match the IC interface specification, and the machine-checked link to
//! [`crate::stable64::Mem`] (a ghost memory token) is deferred to Stable64 v1.
//!
//! Each assumption is recorded as a trust card in `docs/trust-ledger.md`.
//!
//! On non-wasm hosts the functions are unreachable: stable memory only exists inside a canister.
//! Verification on the host still type-checks this module; verification for
//! `--target wasm32-unknown-unknown` compiles the real `ic0` calls.

/// Current number of 64 KiB stable-memory pages.
///
/// Trust card: `stable64_size` (IC interface specification: returns the page count).
pub fn stable64_size() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        ic0::stable64_size()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        unreachable!("stable memory exists only inside a canister")
    }
}

/// Grow stable memory so it has exactly `new_pages` pages; returns the previous page count.
///
/// Trust card: `stable64_grow`. The IC interface returns `-1` on failure; the `ic0` crate's safe
/// wrapper aborts in that case, so this bridge models only normal returns.
pub fn stable64_grow(new_pages: u64) -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        ic0::stable64_grow(new_pages)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = new_pages;
        unreachable!("stable memory exists only inside a canister")
    }
}

/// Copy the selected stable-memory range into `dst`.
///
/// Trust card: `stable64_read` (in-bounds normal return copies exactly `dst.len()` bytes and leaves
/// stable memory unchanged; out-of-bounds calls trap in the IC runtime).
pub fn stable64_read(dst: &mut [u8], offset: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        ic0::stable64_read(dst, offset)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (dst, offset);
        unreachable!("stable memory exists only inside a canister")
    }
}

/// Copy `data` into the selected stable-memory range.
///
/// Trust card: `stable64_write` (in-bounds normal return replaces exactly `data.len()` bytes and
/// leaves every other byte unchanged; out-of-bounds calls trap in the IC runtime).
pub fn stable64_write(data: &[u8], offset: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        ic0::stable64_write(data, offset)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (data, offset);
        unreachable!("stable memory exists only inside a canister")
    }
}
