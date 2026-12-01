//! Stable64 verified memory API (verification build only).
//!
//! [`StableMemory`] is an exclusive guard over the canister's stable memory. It carries a linear
//! ghost token (`Tracked<Mem>`) in a private field and exposes it as its view (`mem@`), so every
//! operation's contract is stated against the Stable64 model. The effects are trusted wrappers over
//! `crate::bridge::imp`; clients are proved against their contracts.
//!
//! This module is compiled only with `--features verus`: ordinary consumers use the token-free
//! `crate::bridge` API and never see `vstd`.
//!
//! Trust boundary (cards in `docs/trust-ledger.md`): the guard's view mirrors the live stable
//! memory; the effect bodies implement their contracts (the host backend is tested); a grow request
//! that satisfies the precondition is assumed to be granted.
//!
//! # One guard at a time
//!
//! [`StableMemory::open`] traps when a guard is already live, and dropping the guard releases it
//! (RAII). The token never leaves the guard, so two views of the same memory can never coexist. A
//! client that opens twice still verifies, but the second `open` never returns normally, and every
//! claim here is about normal returns. While a guard is live, the plain `crate::bridge` mutators
//! (`stable64_write`, `stable64_grow`) also trap. A message that traps rolls the live flag back with
//! the rest of the heap; an upgrade or reinstall resets it.

#[allow(unused_imports)]
use vstd::prelude::*;

verus! {

// Specification functions exist only in verification builds.
#[cfg(verus_keep_ghost)]
use crate::stable64::{
    grow_to, le_bytes, le_u32, max_pages, read as model_read, u32s, valid, write as model_write,
};
use crate::stable64::Mem;

/// Exclusive guard over the canister's stable memory; its view is the Stable64 model value.
///
/// Zero-sized at run time: the token field is ghost and erased by compilation.
pub struct StableMemory {
    // Ghost: read only by specifications, erased from the plain build.
    #[allow(dead_code)]
    mem: Tracked<Mem>,
}

impl View for StableMemory {
    type V = Mem;

    /// The model value of the live stable memory.
    closed spec fn view(&self) -> Mem {
        self.mem@
    }
}

impl StableMemory {
    /// Every guard's view is a well-formed Stable64 memory, so clients never carry `valid`.
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        valid(self.mem@)
    }

    /// Acquire the guard.
    ///
    /// The page count is observed from the bridge (use [`StableMemory::pages`]); the byte content
    /// is deliberately unconstrained, so acquisition works on a fresh canister and after an upgrade
    /// without reading memory. Traps if a guard is already live.
    #[verifier::external_body]
    pub fn open() -> (r: Self)
        ensures
            valid(r@),
    {
        crate::bridge::imp::acquire_token();
        StableMemory { mem: Tracked::assume_new() }
    }

    /// Release the guard now instead of at the end of its scope.
    ///
    /// Verified code cannot call `core::mem::drop` in this Verus release; consuming the guard here
    /// runs its `Drop` and makes any later use a move error.
    pub fn close(self) {
    }

    /// Current page count. Also states that the view is well formed, which clients can use
    /// for byte-length arithmetic (`bytes.len() == pages * 65536`).
    pub fn pages(&self) -> (r: u64)
        ensures
            r == self@.pages,
            valid(self@),
    {
        proof {
            use_type_invariant(self);
        }
        self.size()
    }

    #[verifier::external_body]
    fn size(&self) -> (r: u64)
        ensures
            r == self@.pages,
    {
        crate::bridge::imp::size()
    }

    /// Write `data` at `offset`; the view takes the model's write transition.
    #[verifier::external_body]
    pub fn write(&mut self, data: &[u8], offset: u64)
        requires
            offset as int + data@.len() <= old(self)@.bytes.len(),
        ensures
            final(self)@ == model_write(old(self)@, offset, data@).unwrap(),
    {
        crate::bridge::imp::write(data, offset);
    }

    /// Read `dst.len()` bytes at `offset` into `dst`.
    #[verifier::external_body]
    pub fn read(&self, dst: &mut [u8], offset: u64)
        requires
            offset as int + old(dst)@.len() <= self@.bytes.len(),
        ensures
            final(dst)@ == model_read(self@, offset, old(dst)@.len() as u64).unwrap(),
    {
        crate::bridge::imp::read(dst, offset);
    }

    /// Grow by `additional_pages` pages (the IC system API's delta form); returns the old page
    /// count.
    ///
    /// Clients that want an absolute size compute the delta from [`StableMemory::pages`]. A subnet
    /// refusal (`u64::MAX` from the bridge) traps the canister rather than letting clients continue
    /// with a view that no longer matches memory.
    #[verifier::external_body]
    pub fn grow(&mut self, additional_pages: u64) -> (r: u64)
        requires
            old(self)@.pages as int + additional_pages as int <= max_pages(),
        ensures
            r == old(self)@.pages,
            final(self)@ == grow_to(
                old(self)@,
                (old(self)@.pages as int + additional_pages as int) as u64,
            ).unwrap(),
    {
        let old_pages = crate::bridge::imp::grow(additional_pages);
        if old_pages == u64::MAX {
            panic!("stable64_grow was refused; aborting instead of keeping a stale view");
        }
        old_pages
    }

    /// Grow to at least `target` pages; a no-op when memory is already that large.
    pub fn ensure_pages(&mut self, target: u64)
        requires
            target as int <= max_pages(),
        ensures
            valid(final(self)@),
            final(self)@.pages == if old(self)@.pages >= target { old(self)@.pages } else { target },
            final(self)@.bytes.len() == final(self)@.pages as int * 65536,
            final(self)@.bytes.subrange(0, old(self)@.bytes.len() as int) == old(self)@.bytes,
            u32s(final(self)@).subrange(0, u32s(old(self)@).len() as int) == u32s(old(self)@),
    {
        proof {
            use_type_invariant(&*self);
        }
        let pages = self.pages();
        if pages < target {
            let ghost before = self@;
            self.grow(target - pages);
            proof {
                crate::stable64::grow_to_valid(before, self@, target);
                let after = self@;
                assert(after.bytes.subrange(0, before.bytes.len() as int) =~= before.bytes);
                assert(u32s(after).subrange(0, u32s(before).len() as int) =~= u32s(before)) by {
                    assert forall|j: int| 0 <= j < u32s(before).len() implies #[trigger] u32s(
                        after,
                    )[j] == u32s(before)[j] by {
                        assert(after.bytes[4 * j] == before.bytes[4 * j]);
                        assert(after.bytes[4 * j + 1] == before.bytes[4 * j + 1]);
                        assert(after.bytes[4 * j + 2] == before.bytes[4 * j + 2]);
                        assert(after.bytes[4 * j + 3] == before.bytes[4 * j + 3]);
                    }
                }
            }
        } else {
            proof {
                assert(self@.bytes.subrange(0, self@.bytes.len() as int) =~= self@.bytes);
                assert(u32s(self@).subrange(0, u32s(self@).len() as int) =~= u32s(self@));
            }
        }
    }

    /// Read element `i` of the `u32` view (`stable64::u32s`, a specification function).
    pub fn read_u32(&self, i: u64) -> (r: u32)
        requires
            4 * i as int + 4 <= self@.bytes.len(),
        ensures
            r == u32s(self@)[i as int],
    {
        proof {
            use_type_invariant(self);
        }
        let mut buf = [0u8; 4];
        self.read(&mut buf, 4 * i);
        let r = (buf[0] as u32) | ((buf[1] as u32) << 8u32) | ((buf[2] as u32) << 16u32) | ((
        buf[3] as u32) << 24u32);
        proof {
            let o = 4 * i as int;
            assert(buf@ == self@.bytes.subrange(o, o + 4));
            assert(buf@[0] == self@.bytes[o] && buf@[1] == self@.bytes[o + 1]);
            assert(buf@[2] == self@.bytes[o + 2] && buf@[3] == self@.bytes[o + 3]);
        }
        r
    }

    /// Read `dst.len()` elements of the `u32` view, starting at element `i`, straight into `dst`
    /// with one stable-memory read.
    pub fn read_u32s_into(&self, i: u64, dst: &mut [u32])
        requires
            4 * (i as int + old(dst)@.len()) <= self@.bytes.len(),
        ensures
            final(dst)@ == u32s(self@).subrange(i as int, i as int + old(dst)@.len()),
    {
        proof {
            use_type_invariant(self);
        }
        let ghost n = dst@.len();
        self.read_u32s_raw(i, dst);
        proof {
            assert(final(dst)@ =~= u32s(self@).subrange(i as int, i as int + n));
        }
    }

    /// Write `src` over elements `i..i + src.len()` of the `u32` view with one stable-memory
    /// write; every other element keeps its value and the page count is unchanged.
    pub fn write_u32s(&mut self, i: u64, src: &[u32])
        requires
            4 * (i as int + src@.len()) <= old(self)@.bytes.len(),
        ensures
            valid(final(self)@),
            final(self)@.pages == old(self)@.pages,
            u32s(final(self)@) == u32s(old(self)@).subrange(0, i as int) + src@ + u32s(old(self)@).subrange(
                i as int + src@.len(),
                u32s(old(self)@).len() as int,
            ),
    {
        proof {
            use_type_invariant(&*self);
        }
        let ghost old_mem = self@;
        self.write_u32s_raw(i, src);
        proof {
            let new_mem = self@;
            let n = src@.len() as int;
            let bs = le_bytes(src@);
            let wo = u32s(old_mem);
            let wn = u32s(new_mem);
            let expect = wo.subrange(0, i as int) + src@ + wo.subrange(i as int + n, wo.len() as int);
            crate::stable64::write_preserves_len(old_mem, (4 * i) as u64, bs);
            assert forall|x: int| 0 <= x < wn.len() implies #[trigger] wn[x] == expect[x] by {
                let b = 4 * x;
                if i <= x < i + n {
                    let t = x - i;
                    crate::stable64::le_bytes_round_trip(src@, t);
                    assert(new_mem.bytes[b] == bs[4 * t] && new_mem.bytes[b + 1] == bs[4 * t + 1]);
                    assert(new_mem.bytes[b + 2] == bs[4 * t + 2] && new_mem.bytes[b + 3] == bs[4 * t + 3]);
                } else {
                    assert(new_mem.bytes[b] == old_mem.bytes[b] && new_mem.bytes[b + 1] == old_mem.bytes[b + 1]);
                    assert(new_mem.bytes[b + 2] == old_mem.bytes[b + 2] && new_mem.bytes[b + 3] == old_mem.bytes[b + 3]);
                }
            }
            assert(wn =~= expect);
        }
    }

    /// Trusted: on a little-endian target the bytes of a `[u32]` are each element's little-endian
    /// bytes, so reading those bytes into `dst` sets each element to the matching stored `u32`.
    #[verifier::external_body]
    fn read_u32s_raw(&self, i: u64, dst: &mut [u32])
        requires
            4 * (i as int + old(dst)@.len()) <= self@.bytes.len(),
        ensures
            final(dst)@.len() == old(dst)@.len(),
            forall|t: int|
                0 <= t < old(dst)@.len() ==> #[trigger] final(dst)@[t] == le_u32(self@.bytes, 4 * (i + t)),
    {
        crate::bridge::imp::read_u32s(dst, 4 * i);
    }

    /// Trusted: writing the bytes of a `[u32]` on a little-endian target writes each element's
    /// little-endian bytes.
    #[verifier::external_body]
    fn write_u32s_raw(&mut self, i: u64, src: &[u32])
        requires
            4 * (i as int + src@.len()) <= old(self)@.bytes.len(),
        ensures
            final(self)@ == model_write(old(self)@, (4 * i) as u64, le_bytes(src@)).unwrap(),
    {
        crate::bridge::imp::write_u32s(src, 4 * i);
    }

    /// Write element `i` of the `u32` view: the view changes at `i` only and the page count is
    /// unchanged.
    pub fn write_u32(&mut self, i: u64, v: u32)
        requires
            4 * i as int + 4 <= old(self)@.bytes.len(),
        ensures
            valid(final(self)@),
            final(self)@.pages == old(self)@.pages,
            u32s(final(self)@) == u32s(old(self)@).update(i as int, v),
    {
        proof {
            use_type_invariant(&*self);
        }
        let buf = [v as u8, (v >> 8u32) as u8, (v >> 16u32) as u8, (v >> 24u32) as u8];
        let ghost before = self@;
        self.write(&buf, 4 * i);
        proof {
            let o = 4 * i as int;
            let after = self@;
            assert(after.bytes.len() == before.bytes.len());
            assert forall|k: int| 0 <= k < 4 implies #[trigger] after.bytes[o + k] == buf@[k] by {}
            assert forall|b: int|
                0 <= b < before.bytes.len() && !(o <= b < o + 4) implies #[trigger] after.bytes[b]
                == before.bytes[b] by {}
            let b0 = buf@[0];
            let b1 = buf@[1];
            let b2 = buf@[2];
            let b3 = buf@[3];
            assert((b0 as u32) | ((b1 as u32) << 8u32) | ((b2 as u32) << 16u32) | ((b3 as u32)
                << 24u32) == v) by (bit_vector)
                requires
                    b0 == v as u8,
                    b1 == (v >> 8u32) as u8,
                    b2 == (v >> 16u32) as u8,
                    b3 == (v >> 24u32) as u8,
            ;
            assert(u32s(after) =~= u32s(before).update(i as int, v)) by {
                assert forall|j: int| 0 <= j < u32s(after).len() implies #[trigger] u32s(after)[j]
                    == u32s(before).update(i as int, v)[j] by {
                    if j != i as int {
                        let p = 4 * j;
                        assert(after.bytes[p] == before.bytes[p]);
                        assert(after.bytes[p + 1] == before.bytes[p + 1]);
                        assert(after.bytes[p + 2] == before.bytes[p + 2]);
                        assert(after.bytes[p + 3] == before.bytes[p + 3]);
                    }
                }
            }
        }
    }

    /// Client: write `data` at `offset`, then read the same range into `dst`.
    ///
    /// The bytes read back are exactly the bytes written, and the view takes the write transition.
    pub fn write_then_read(&mut self, data: &[u8], offset: u64, dst: &mut [u8])
        requires
            offset as int + data@.len() <= old(self)@.bytes.len(),
            data@.len() == old(dst)@.len(),
        ensures
            forall |i: int| 0 <= i < data@.len() ==> #[trigger] final(dst)@[i] == data@[i],
            final(self)@ == model_write(old(self)@, offset, data@).unwrap(),
    {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = self@;
        self.write(data, offset);
        self.read(dst, offset);
        assert forall |i: int| 0 <= i < data@.len() implies #[trigger] final(dst)@[i] == data@[i] by {
            crate::stable64::write_read_back(before, offset, data@, i);
        }
    }
}

/// Acceptance driver: acquire the guard, ensure at least one page, write `data` at offset 0, read
/// it back into `dst`, and release the guard on return. Used by the proof fixture across the crate
/// boundary.
///
/// It opens its own guard, so it traps when called while the caller holds one.
pub fn write_read_on_page_zero(data: &[u8], dst: &mut [u8])
    requires
        data@.len() == old(dst)@.len(),
        data@.len() as int <= 65536,
    ensures
        forall |i: int| #![auto] 0 <= i < data@.len() ==> final(dst)@[i] == data@[i],
{
    let mut mem = StableMemory::open();
    mem.ensure_pages(1);
    mem.write_then_read(data, 0, dst);
}

}

/// Releases the guard (trusted: `docs/trust-ledger.md`, "Single live guard").
#[cfg_attr(verus_keep_ghost, verifier::external)]
impl Drop for StableMemory {
    fn drop(&mut self) {
        crate::bridge::imp::release_token();
    }
}
