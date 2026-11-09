//! Stable64 primitives.
//!
//! Status: skeleton. `page_bytes` is an arithmetic smoke test for the proof pipeline; the real
//! byte-transition model and its bridges arrive with the four-gate plan.

// Macro imports are per-module: real Verus macros under the `verus` feature, no-op stubs otherwise.
#[cfg(not(feature = "verus"))]
#[allow(unused_imports)]
use verus_ic_stub::*;
#[cfg(feature = "verus")]
#[allow(unused_imports)]
use vstd::prelude::*;

#[cfg(feature = "verus")]
verus! {
    /// Number of bytes in `pages` 64 KiB IC stable-memory pages, as a mathematical integer.
    pub open spec fn page_bytes_spec(pages: u64) -> int {
        pages as int * 65536
    }
}

/// Number of bytes in `pages` 64 KiB IC stable-memory pages.
///
/// The precondition bounds the input so the multiplication cannot overflow `u64`.
#[verus_spec(r =>
    requires pages < 1_000_000,
    ensures  r as int == page_bytes_spec(pages),
)]
pub fn page_bytes(pages: u64) -> u64 {
    pages * 65536
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_page_is_64_kib() {
        assert_eq!(page_bytes(1), 65_536);
    }

    #[test]
    fn zero_pages_is_zero() {
        assert_eq!(page_bytes(0), 0);
    }
}
