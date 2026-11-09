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

/// A downstream proof can consume the Stable64 model lemmas: after a successful write, reading
/// the written range returns exactly the written bytes.
proof fn model_roundtrip(mem: verus_ic::stable64::Mem, offset: u64, data: Seq<u8>)
    requires
        verus_ic::stable64::valid(mem),
        verus_ic::stable64::write(mem, offset, data) is Some,
    ensures
        forall |i: int|
            0 <= i < data.len() ==> #[trigger] verus_ic::stable64::read(
                verus_ic::stable64::write(mem, offset, data).unwrap(),
                offset,
                data.len() as u64,
            ).unwrap()[i] == data[i],
{
    verus_ic::stable64::write_then_read_roundtrip(mem, offset, data);
}

}
