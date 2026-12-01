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

#[cfg(feature = "verus")]
#[allow(unused_imports)]
use vstd::prelude::*;

#[cfg(feature = "verus")]
verus! {

use crate::stable64::{
    grow_to, max_pages, read as model_read, valid, write as model_write, Mem,
};

/// Exclusive guard over the canister's stable memory; its view is the Stable64 model value.
///
/// Zero-sized at run time: the token field is ghost and erased by compilation.
pub struct StableMemory {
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

    /// Current page count.
    #[verifier::external_body]
    pub fn pages(&self) -> (r: u64)
        ensures
            r == self@.pages,
    {
        crate::bridge::imp::size()
    }

    /// Write `data` at `offset`; the view takes the model's write transition.
    #[verifier::external_body]
    pub fn write(&mut self, data: &[u8], offset: u64)
        requires
            valid(old(self)@),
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
            valid(self@),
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
            valid(old(self)@),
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
            valid(old(self)@),
            target as int <= max_pages(),
        ensures
            valid(final(self)@),
            final(self)@.pages == if old(self)@.pages >= target { old(self)@.pages } else { target },
            final(self)@.bytes.len() == final(self)@.pages as int * 65536,
    {
        let pages = self.pages();
        if pages < target {
            let ghost before = self@;
            self.grow(target - pages);
            proof { crate::stable64::grow_to_valid(before, self@, target); }
        }
    }

    /// Client: write `data` at `offset`, then read the same range into `dst`.
    ///
    /// The bytes read back are exactly the bytes written, and the view takes the write transition.
    pub fn write_then_read(&mut self, data: &[u8], offset: u64, dst: &mut [u8])
        requires
            valid(old(self)@),
            offset as int + data@.len() <= old(self)@.bytes.len(),
            data@.len() == old(dst)@.len(),
        ensures
            forall |i: int| 0 <= i < data@.len() ==> #[trigger] final(dst)@[i] == data@[i],
            final(self)@ == model_write(old(self)@, offset, data@).unwrap(),
    {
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
#[cfg(feature = "verus")]
#[verifier::external]
impl Drop for StableMemory {
    fn drop(&mut self) {
        crate::bridge::imp::release_token();
    }
}
