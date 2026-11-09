//! Plain (release-build) interface of the Stable64 v1 acceptance driver.
//!
//! This is the dual-interface mirror of `crate::token::write_read_on_page_zero`: the verified
//! version threads a tracked token and proves the read-back contract; this version runs the same
//! algorithm through the token-free bridge so a release canister can execute it. Host tests keep
//! the two behaviours aligned (same backend, same observations).
//!
//! Preconditions (documented, not enforced at the type level): `data.len() == dst.len()` and
//! `data.len() <= 64 KiB` (the driver grows to at least one page).

use crate::bridge::{stable64_grow, stable64_read, stable64_size, stable64_write};

/// Write `data` at offset 0 and read it back into `dst`, growing to at least one page.
pub fn write_read_on_page_zero(data: &[u8], dst: &mut [u8]) {
    assert_eq!(
        data.len(),
        dst.len(),
        "data and dst must have equal lengths"
    );
    assert!(data.len() <= 65_536, "the driver is bounded to one page");
    let pages = stable64_size();
    let refused = stable64_grow(pages.max(1) - pages) == u64::MAX;
    assert!(
        !refused,
        "stable64_grow was refused; aborting instead of continuing"
    );
    stable64_write(data, 0);
    stable64_read(dst, 0);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::write_read_on_page_zero;
    use crate::bridge::{reset_native_memory, stable64_size};

    #[test]
    fn roundtrip_reads_back_written_bytes() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        reset_native_memory(0);
        let data = [1u8, 2, 3, 4];
        let mut dst = [0u8; 4];
        write_read_on_page_zero(&data, &mut dst);
        assert_eq!(dst, data);
    }

    #[test]
    fn driver_grows_empty_memory_to_one_page() {
        let _guard = crate::native_test_lock::LOCK.lock().unwrap();
        reset_native_memory(0);
        let data = [5u8; 8];
        let mut dst = [0u8; 8];
        write_read_on_page_zero(&data, &mut dst);
        assert_eq!(stable64_size(), 1);
        assert_eq!(dst, data);
    }
}
