//! Trusted bindings to the IC canister Stable64 system API.
//!
//! This module is the single implementation of the four Stable64 effects. It exposes a plain,
//! token-free API to ordinary Rust consumers and a `pub(crate)` effect layer ([`imp`]) that the
//! verified token API in `crate::token` wraps with contracts.
//!
//! The effects are trusted, not verified:
//!
//! - on `wasm32` they call `ic0`;
//! - on the host they drive a `Mutex<Vec<u8>>` backend with the same normal-return semantics, used
//!   by host tests and by the token API's host proofs.
//!
//! Each assumption is recorded as a trust card in `docs/trust-ledger.md`. Out-of-bounds calls
//! panic/trap and are outside every contract in this crate.

pub(crate) mod imp {
    /// Bytes in one IC stable-memory page (64 KiB), owned by the Stable64 model.
    const PAGE_BYTES: usize = crate::stable64::PAGE_BYTES as usize;

    #[cfg(target_arch = "wasm32")]
    mod sys {
        pub(super) fn size() -> u64 {
            ic0::stable64_size()
        }

        pub(super) fn grow(additional_pages: u64) -> u64 {
            ic0::stable64_grow(additional_pages)
        }

        pub(super) fn read(dst: &mut [u8], offset: u64) {
            ic0::stable64_read(dst, offset)
        }

        pub(super) fn write(data: &[u8], offset: u64) {
            ic0::stable64_write(data, offset)
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    mod sys {
        use std::sync::Mutex;

        use super::PAGE_BYTES;

        static MEMORY: Mutex<Vec<u8>> = Mutex::new(Vec::new());

        fn with_memory<R>(f: impl FnOnce(&mut Vec<u8>) -> R) -> R {
            let mut memory = MEMORY.lock().expect("native stable memory lock poisoned");
            f(&mut memory)
        }

        pub(super) fn size() -> u64 {
            with_memory(|memory| (memory.len() / PAGE_BYTES) as u64)
        }

        pub(super) fn grow(additional_pages: u64) -> u64 {
            with_memory(|memory| {
                let old_pages = (memory.len() / PAGE_BYTES) as u64;
                memory.resize(
                    (old_pages as usize + additional_pages as usize) * PAGE_BYTES,
                    0,
                );
                old_pages
            })
        }

        pub(super) fn read(dst: &mut [u8], offset: u64) {
            with_memory(|memory| {
                let start = offset as usize;
                dst.copy_from_slice(&memory[start..start + dst.len()]);
            })
        }

        pub(super) fn write(data: &[u8], offset: u64) {
            with_memory(|memory| {
                let start = offset as usize;
                memory[start..start + data.len()].copy_from_slice(data);
            })
        }

        /// Host-only test hook: replace the backend with `pages` zeroed pages.
        pub(crate) fn reset(pages: u64) {
            with_memory(|memory| memory.resize(pages as usize * PAGE_BYTES, 0));
        }
    }

    use core::sync::atomic::{AtomicBool, Ordering};

    /// Whether a verified memory guard is live (`token::StableMemory::open`, not yet dropped).
    ///
    /// Canister heap state: it survives between messages, is rolled back when a message traps, and
    /// is reset by an upgrade or reinstall.
    static TOKEN_LIVE: AtomicBool = AtomicBool::new(false);

    /// Mark a guard live; traps if one already is, so two guards never coexist.
    #[cfg_attr(not(feature = "verus"), allow(dead_code))]
    pub(crate) fn acquire_token() {
        if TOKEN_LIVE.swap(true, Ordering::SeqCst) {
            panic!(
                "verus-ic: a stable-memory guard is already live; drop it before opening another"
            );
        }
    }

    /// Mark the live guard as released.
    #[cfg_attr(not(feature = "verus"), allow(dead_code))]
    pub(crate) fn release_token() {
        TOKEN_LIVE.store(false, Ordering::SeqCst);
    }

    /// Trap if a guard is live: plain mutations would make its view stale.
    pub(crate) fn assert_no_live_token(operation: &str) {
        if TOKEN_LIVE.load(Ordering::SeqCst) {
            panic!("verus-ic: plain {operation} while a stable-memory guard is live");
        }
    }

    pub(crate) fn size() -> u64 {
        sys::size()
    }

    pub(crate) fn grow(additional_pages: u64) -> u64 {
        sys::grow(additional_pages)
    }

    pub(crate) fn read(dst: &mut [u8], offset: u64) {
        sys::read(dst, offset)
    }

    pub(crate) fn write(data: &[u8], offset: u64) {
        sys::write(data, offset)
    }

    /// Host-only test hook; unavailable inside a canister.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn reset_native_memory(pages: u64) {
        release_token();
        sys::reset(pages)
    }
}

/// Current number of 64 KiB stable-memory pages.
///
/// Trust card: `stable64_size` (IC interface specification: returns the page count).
pub fn stable64_size() -> u64 {
    imp::size()
}

/// Grow stable memory by `additional_pages` pages; returns the previous page count.
///
/// This matches the IC system API (`ic0.stable64_grow` takes a delta, not an absolute size).
/// Clients that want an absolute size compute `target - current_pages` from [`stable64_size`].
///
/// Trust card: `stable64_grow`. The IC interface returns the previous page count on success and
/// `-1` (represented as `u64::MAX` by the `ic0` crate) when the subnet refuses the growth; the
/// bridge does not abort, so callers that require success must check for `u64::MAX`. The verified
/// token wrapper treats a refusal as a trap instead of continuing with a stale token.
///
/// Traps while a verified memory guard (`token::StableMemory`) is live.
pub fn stable64_grow(additional_pages: u64) -> u64 {
    imp::assert_no_live_token("stable64_grow");
    imp::grow(additional_pages)
}

/// Copy the selected stable-memory range into `dst`.
///
/// Trust card: `stable64_read` (in-bounds normal return copies exactly `dst.len()` bytes and leaves
/// stable memory unchanged; out-of-bounds calls trap in the IC runtime).
pub fn stable64_read(dst: &mut [u8], offset: u64) {
    imp::read(dst, offset)
}

/// Copy `data` into the selected stable-memory range.
///
/// Trust card: `stable64_write` (in-bounds normal return replaces exactly `data.len()` bytes and
/// leaves every other byte unchanged; out-of-bounds calls trap in the IC runtime).
///
/// Traps while a verified memory guard (`token::StableMemory`) is live.
pub fn stable64_write(data: &[u8], offset: u64) {
    imp::assert_no_live_token("stable64_write");
    imp::write(data, offset)
}

/// Host-only test hook: replace the native backend with `pages` zeroed pages.
///
/// Exists so host tests and fixtures can exercise the bridge semantics; unavailable inside a
/// canister.
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn reset_native_memory(pages: u64) {
    imp::reset_native_memory(pages);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::imp;

    #[test]
    fn size_and_grow_round_trip() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        imp::reset_native_memory(0);
        assert_eq!(imp::size(), 0);
        assert_eq!(imp::grow(2), 0);
        assert_eq!(imp::size(), 2);
        assert_eq!(imp::grow(2), 2);
        assert_eq!(imp::size(), 4);
    }

    #[test]
    fn write_then_read_same_range() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        imp::reset_native_memory(1);
        let data = [7u8, 8, 9, 10];
        imp::write(&data, 16);
        let mut dst = [0u8; 4];
        imp::read(&mut dst, 16);
        assert_eq!(dst, data);
    }

    #[test]
    fn growth_zero_fills_new_pages() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        imp::reset_native_memory(1);
        imp::write(&[1, 2, 3], 0);
        imp::grow(1);
        let mut dst = [9u8; 3];
        imp::read(&mut dst, 65_536);
        assert_eq!(dst, [0u8; 3]);
        let mut prefix = [0u8; 3];
        imp::read(&mut prefix, 0);
        assert_eq!(prefix, [1, 2, 3]);
    }

    fn panics(f: impl FnOnce() + std::panic::UnwindSafe) -> bool {
        std::panic::catch_unwind(f).is_err()
    }

    #[test]
    fn second_token_traps_until_release() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        imp::reset_native_memory(1);
        imp::acquire_token();
        assert!(panics(imp::acquire_token), "a second live token must trap");
        imp::release_token();
        imp::acquire_token();
        imp::release_token();
    }

    #[test]
    fn plain_mutations_trap_while_token_is_live() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        imp::reset_native_memory(1);
        imp::acquire_token();
        assert!(panics(|| super::stable64_write(&[1], 0)));
        assert!(panics(|| {
            super::stable64_grow(1);
        }));
        let mut dst = [0u8; 1];
        super::stable64_read(&mut dst, 0); // reads do not make the token stale
        assert_eq!(super::stable64_size(), 1);
        imp::release_token();
        super::stable64_write(&[1], 0);
        imp::reset_native_memory(0);
    }
}
