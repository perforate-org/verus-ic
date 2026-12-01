//! Internal proof fixture.
//!
//! It proves that a downstream crate can use `verus-ic`'s specification functions, executable
//! contracts and the Stable64 v1 token API across the crate boundary. Build it with
//! `--features verus` under the pinned Verus release.

#[cfg(feature = "verus")]
#[allow(unused_imports)]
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

/// Cross-crate v1 client: the token API's acceptance driver is usable across the crate boundary.
fn token_roundtrip() {
    let data = [1u8, 2, 3, 4];
    let mut dst = [0u8; 4];
    verus_ic::token::write_read_on_page_zero(&data, &mut dst);
    assert(dst@[0] == data@[0]);
    assert(dst@[1] == data@[1]);
    assert(dst@[2] == data@[2]);
    assert(dst@[3] == data@[3]);
}


/// Cross-crate guard client: open, size to one page, write and read back; the guard is released
/// when it goes out of scope.
fn guard_roundtrip() {
    let mut mem = verus_ic::token::StableMemory::open();
    mem.ensure_pages(1);
    let mut dst = [0u8; 2];
    mem.write_then_read(&[7u8, 8], 10, &mut dst);
    assert(dst@[0] == 7u8 && dst@[1] == 8u8);
    mem.write(&[9u8], 10);
    let mut one = [0u8; 1];
    mem.read(&mut one, 10);
    assert(one@[0] == 9u8);
}

}
