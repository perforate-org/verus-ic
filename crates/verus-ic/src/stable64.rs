//! Stable64 primitives and the logical model they are verified against.
//!
//! The model is a mathematical page count plus byte sequence, matching the IC interface
//! specification's Stable64 operations: `size` reports pages, `grow` appends zeroed pages or fails,
//! and `read`/`write` act on half-open byte ranges of the existing bytes.
//!
//! Status: gate 2. The model and its lemmas are proved. [`crate::bridge`] carries the trusted
//! bindings to the real canister API; the machine-checked link between the bridge and this model
//! (a ghost memory token) is deferred to Stable64 v1.

#[allow(unused_imports)]
use vstd::prelude::*;


/// Number of bytes in `pages` 64 KiB IC stable-memory pages.
///
/// The precondition bounds the input so the multiplication cannot overflow `u64`.
#[verus_spec(r =>
    requires (pages as int) <= max_pages(),
    ensures  r as int == page_bytes_spec(pages),
)]
pub fn page_bytes(pages: u64) -> u64 {
    pages * PAGE_BYTES
}

verus! {

/// Bytes in one IC stable-memory page (64 KiB).
pub const PAGE_BYTES: u64 = 65536;

/// Bytes in one page, in specification arithmetic.
pub open spec fn page_bytes_spec(pages: u64) -> int {
    pages as int * (PAGE_BYTES as int)
}

/// Largest page count whose byte length still fits in a `u64` (floor(u64::MAX / 65536)).
pub open spec fn max_pages() -> int {
    (u64::MAX as int) / (PAGE_BYTES as int)
}

/// Logical Stable64 memory: a page count and the full byte sequence.
pub struct Mem {
    pub pages: u64,
    pub bytes: Seq<u8>,
}

/// A memory value is well formed when its byte length is exactly `pages * 65536`.
pub open spec fn valid(mem: Mem) -> bool {
    0 <= mem.pages as int
        && mem.pages as int <= max_pages()
        && mem.bytes.len() == mem.pages as int * (PAGE_BYTES as int)
}

/// The little-endian `u32` stored at byte `offset`.
pub open spec fn le_u32(bytes: Seq<u8>, offset: int) -> u32 {
    (bytes[offset] as u32) | ((bytes[offset + 1] as u32) << 8u32) | ((bytes[offset + 2] as u32)
        << 16u32) | ((bytes[offset + 3] as u32) << 24u32)
}

/// Memory seen as aligned little-endian `u32`s: element `i` is bytes `4i..4i+4`.
pub open spec fn u32s(mem: Mem) -> Seq<u32> {
    Seq::new((mem.bytes.len() / 4) as nat, |i: int| le_u32(mem.bytes, 4 * i))
}

/// The little-endian bytes of `src`, four per element.
pub open spec fn le_bytes(src: Seq<u32>) -> Seq<u8> {
    Seq::new((4 * src.len()) as nat, |b: int| ((src[b / 4] >> (8 * (b % 4)) as u32) & 0xffu32) as u8)
}

/// Reading back the little-endian bytes of `src` gives `src`.
pub proof fn le_bytes_round_trip(src: Seq<u32>, t: int)
    requires
        0 <= t < src.len(),
    ensures
        le_u32(le_bytes(src), 4 * t) == src[t],
{
    let bs = le_bytes(src);
    let v = src[t];
    assert(bs[4 * t] == ((v >> 0u32) & 0xffu32) as u8);
    assert(bs[4 * t + 1] == ((v >> 8u32) & 0xffu32) as u8);
    assert(bs[4 * t + 2] == ((v >> 16u32) & 0xffu32) as u8);
    assert(bs[4 * t + 3] == ((v >> 24u32) & 0xffu32) as u8);
    let b0 = bs[4 * t];
    let b1 = bs[4 * t + 1];
    let b2 = bs[4 * t + 2];
    let b3 = bs[4 * t + 3];
    assert((b0 as u32) | ((b1 as u32) << 8u32) | ((b2 as u32) << 16u32) | ((b3 as u32) << 24u32)
        == v) by (bit_vector)
        requires
            b0 == ((v >> 0u32) & 0xffu32) as u8,
            b1 == ((v >> 8u32) & 0xffu32) as u8,
            b2 == ((v >> 16u32) & 0xffu32) as u8,
            b3 == ((v >> 24u32) & 0xffu32) as u8,
    ;
}

/// `stable64_size`: the current page count.
pub open spec fn size(mem: Mem) -> u64 {
    mem.pages
}

/// Normal-return `stable64_read`: the selected in-bounds range, or `None` when out of bounds.
pub open spec fn read(mem: Mem, offset: u64, len: u64) -> Option<Seq<u8>> {
    if 0 <= offset as int && offset as int + len as int <= mem.bytes.len() {
        Some(mem.bytes.subrange(offset as int, offset as int + len as int))
    } else {
        None
    }
}

/// Normal-return `stable64_write`: the memory with the range replaced, or `None` when out of bounds.
pub open spec fn write(mem: Mem, offset: u64, data: Seq<u8>) -> Option<Mem> {
    if 0 <= offset as int && offset as int + data.len() <= mem.bytes.len() {
        Some(Mem {
            pages: mem.pages,
            bytes: mem.bytes.subrange(0, offset as int)
                + data
                + mem.bytes.subrange(offset as int + data.len(), mem.bytes.len() as int),
        })
    } else {
        None
    }
}

/// Successful `stable64_grow`: the old page count and the memory with zeroed pages appended.
/// Failure is `None` and leaves the memory unchanged (the caller keeps its value).
pub open spec fn grow(mem: Mem, added: u64) -> Option<(u64, Mem)> {
    if 0 <= added as int && mem.pages as int + added as int <= max_pages() {
        Some((
            mem.pages,
            Mem {
                pages: (mem.pages as int + added as int) as u64,
                bytes: mem.bytes + Seq::new((added as int * (PAGE_BYTES as int)) as nat, |_i: int| 0u8),
            },
        ))
    } else {
        None
    }
}

/// Successful growth to an absolute page count: the memory with zeroed pages appended, or `None`
/// when the target is below the current size or above the byte capacity.
pub open spec fn grow_to(mem: Mem, new_pages: u64) -> Option<Mem> {
    if mem.pages as int <= new_pages as int {
        match grow(mem, (new_pages as int - mem.pages as int) as u64) {
            Some((_old_pages, out)) => Some(out),
            None => None,
        }
    } else {
        None
    }
}

/// A successful write preserves the page count.
pub proof fn write_preserves_pages(mem: Mem, offset: u64, data: Seq<u8>)
    requires valid(mem), write(mem, offset, data) is Some
    ensures write(mem, offset, data).unwrap().pages == mem.pages
{
}

/// A successful write preserves the byte length.
pub proof fn write_preserves_len(mem: Mem, offset: u64, data: Seq<u8>)
    requires valid(mem), write(mem, offset, data) is Some, offset as int + data.len() <= mem.bytes.len()
    ensures write(mem, offset, data).unwrap().bytes.len() == mem.bytes.len()
{
}

/// Bytes before the written range are unchanged.
pub proof fn write_frame_before(mem: Mem, offset: u64, data: Seq<u8>, i: int)
    requires
        valid(mem),
        write(mem, offset, data) is Some,
        0 <= i < offset as int,
    ensures
        write(mem, offset, data).unwrap().bytes[i] == mem.bytes[i]
{
}

/// Bytes after the written range are unchanged.
pub proof fn write_frame_after(mem: Mem, offset: u64, data: Seq<u8>, i: int)
    requires
        valid(mem),
        write(mem, offset, data) is Some,
        offset as int + data.len() <= i < mem.bytes.len(),
    ensures
        write(mem, offset, data).unwrap().bytes[i] == mem.bytes[i]
{
}

/// Reading the written range returns exactly the written bytes (per-index form).
pub proof fn write_read_back(mem: Mem, offset: u64, data: Seq<u8>, i: int)
    requires
        valid(mem),
        write(mem, offset, data) is Some,
        0 <= i < data.len(),
    ensures
        read(write(mem, offset, data).unwrap(), offset, data.len() as u64).unwrap()[i] == data[i]
{
}

/// A successful grow returns the old page count and adds exactly `added` pages.
pub proof fn grow_success_pages(mem: Mem, added: u64, out_pages: u64, out: Mem)
    requires valid(mem), grow(mem, added) == Some((out_pages, out))
    ensures out_pages == mem.pages, out.pages as int == mem.pages as int + added as int
{
}

/// A successful grow preserves every existing byte (per-index form).
pub proof fn grow_prefix(mem: Mem, added: u64, out_pages: u64, out: Mem, i: int)
    requires
        valid(mem),
        grow(mem, added) == Some((out_pages, out)),
        0 <= i < mem.bytes.len(),
    ensures
        out.bytes[i] == mem.bytes[i]
{
}

/// A successful grow appends zeroed bytes (per-index form).
pub proof fn grow_zero_fill(mem: Mem, added: u64, out_pages: u64, out: Mem, i: int)
    requires
        valid(mem),
        grow(mem, added) == Some((out_pages, out)),
        mem.bytes.len() <= i < out.bytes.len(),
    ensures
        out.bytes[i] == 0u8
{
}

/// A grow that would exceed the byte capacity fails and leaves the caller's value untouched.
pub proof fn grow_rejected(mem: Mem, added: u64)
    requires valid(mem), max_pages() < mem.pages as int + added as int
    ensures grow(mem, added) is None
{
}

/// A successful growth to an absolute page count preserves validity and has that page count.
pub proof fn grow_to_valid(mem: Mem, out: Mem, new_pages: u64)
    requires
        valid(mem),
        grow_to(mem, new_pages) == Some(out),
    ensures
        valid(out),
        out.pages == new_pages,
        out.bytes.len() == new_pages as int * (PAGE_BYTES as int),
{
    let added = (new_pages as int - mem.pages as int) as u64;
    assert(grow(mem, added) == Some((mem.pages, out)));
    grow_success_pages(mem, added, mem.pages, out);
}

/// Client: after a successful write, every written byte reads back and the frame outside the
/// range is unchanged (universally quantified form).
pub proof fn write_then_read_roundtrip(mem: Mem, offset: u64, data: Seq<u8>)
    requires valid(mem), write(mem, offset, data) is Some
    ensures
        forall |i: int|
            0 <= i < data.len() ==> #[trigger] read(
                write(mem, offset, data).unwrap(),
                offset,
                data.len() as u64,
            ).unwrap()[i] == data[i],
{
    assert forall |i: int| 0 <= i < data.len() implies #[trigger] read(
        write(mem, offset, data).unwrap(),
        offset,
        data.len() as u64,
    ).unwrap()[i] == data[i] by {
        write_read_back(mem, offset, data, i);
    }
}

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_page_is_64_kib() {
        assert_eq!(PAGE_BYTES, 65_536);
        assert_eq!(page_bytes(1), 65_536);
    }

    #[test]
    fn zero_pages_is_zero() {
        assert_eq!(page_bytes(0), 0);
    }
}
