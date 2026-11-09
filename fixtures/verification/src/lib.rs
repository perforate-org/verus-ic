//! Internal proof fixture.
//!
//! It exists to prove that a downstream crate can use `verus-ic`'s specification functions and
//! executable contracts across the crate boundary. Build it with `--features verus` under the
//! pinned Verus release.

#[cfg(feature = "verus")]
use vstd::prelude::*;

#[cfg(feature = "verus")]
verus! {

/// A consumer contract that calls the proved primitive and relies on its specification.
fn bytes_for_two_pages() -> (r: u64)
    ensures r == 2 * 65536,
{
    verus_ic::stable64::page_bytes(2)
}

/// The exported specification function is usable from a downstream proof.
proof fn page_bytes_spec_is_64k() {
    assert(verus_ic::stable64::page_bytes_spec(1) == 65536);
}

}
