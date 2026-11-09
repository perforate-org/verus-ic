//! Runtime fixture canister.
//!
//! Handlers are thin: they decode Candid, call the plain acceptance driver (the release-build
//! mirror of the verified token client) and return. Stable memory is reached only through the
//! token-free bridge, which shares its effect implementation with the verified token API.

/// Write `data` at offset 0 and read it back through the driver.
#[ic_cdk::update]
pub fn roundtrip(data: Vec<u8>) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    verus_ic::client::write_read_on_page_zero(&data, &mut out);
    out
}

/// Current stable-memory page count.
#[ic_cdk::query]
pub fn pages() -> u64 {
    verus_ic::bridge::stable64_size()
}

/// Read `len` bytes at `offset` from stable memory (fixture observation endpoint).
#[ic_cdk::update]
pub fn read_at(offset: u64, len: u64) -> Vec<u8> {
    let mut out = vec![0u8; len as usize];
    verus_ic::bridge::stable64_read(&mut out, offset);
    out
}

/// Grow stable memory to `new_pages` pages (no-op when already larger).
#[ic_cdk::update]
pub fn grow_to(new_pages: u64) {
    let current = verus_ic::bridge::stable64_size();
    let old = verus_ic::bridge::stable64_grow(new_pages.saturating_sub(current));
    assert_ne!(old, u64::MAX, "stable64_grow was refused");
}
