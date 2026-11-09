//! Stable64 v1 token API (verification build only).
//!
//! A linear ghost token (`Tracked<Mem>`) stands for the canister's stable memory. The four effects
//! are trusted wrappers over `crate::bridge::imp`; their contracts tie the token to the Stable64
//! model. Clients are proved against those contracts.
//!
//! This module is compiled only with `--features verus`: ordinary consumers use the token-free
//! `crate::bridge` API and never see `vstd`.
//!
//! Trust boundary (cards in `docs/trust-ledger.md`): the token mirrors the live stable memory; the
//! effect bodies implement their contracts (the host backend is tested); a grow request that
//! satisfies the precondition is assumed to be granted.

#[cfg(feature = "verus")]
#[allow(unused_imports)]
use vstd::prelude::*;

#[cfg(feature = "verus")]
verus! {

use crate::stable64::{
    grow_to, max_pages, read as model_read, valid, write as model_write, Mem,
};

/// Acquire the memory token.
///
/// The page count is observed from the bridge; the byte content is deliberately unconstrained, so
/// acquisition works on a fresh canister and after an upgrade without reading memory.
#[verifier::external_body]
pub fn open(_unit: ()) -> (pt: (u64, Tracked<Mem>))
    ensures
        valid(pt.1@),
        pt.0 == pt.1@.pages,
{
    let pages = crate::bridge::imp::size();
    (pages, Tracked::assume_new())
}

/// Acceptance driver: acquire the token, ensure at least one page, write `data` at offset 0 and
/// read it back into `dst`. Used by the proof fixture across the crate boundary.
pub fn write_read_on_page_zero(data: &[u8], dst: &mut [u8])
    requires
        data@.len() == dst@.len(),
        data@.len() as int <= 65536,
    ensures
        forall |i: int| #![auto] 0 <= i < data@.len() ==> final(dst)@[i] == data@[i],
{
    let (pages, Tracked(mut token)) = open(());
    let target = if pages >= 1 { pages } else { 1 };
    let additional = target - pages;
    let ghost before = token;
    grow(Tracked(&mut token), additional);
    proof { crate::stable64::grow_to_valid(before, token, target); }
    assert(valid(token));
    assert(token.pages == target);
    assert(token.bytes.len() == target as int * 65536);
    assert(65536 <= token.bytes.len());
    assert(data@.len() as int <= token.bytes.len());
    write_then_read(Tracked(&mut token), data, 0, dst);
}

/// Current page count, stated equal to the token's page count.
#[verifier::external_body]
pub fn size(Tracked(t): Tracked<&Mem>) -> (r: u64)
    ensures
        r == t.pages,
{
    crate::bridge::imp::size()
}

/// Write `data` at `offset`; the token takes the model's write transition.
#[verifier::external_body]
pub fn write(Tracked(t): Tracked<&mut Mem>, data: &[u8], offset: u64)
    requires
        valid(*old(t)),
        offset as int + data@.len() <= old(t).bytes.len(),
    ensures
        *final(t) == model_write(*old(t), offset, data@).unwrap(),
{
    crate::bridge::imp::write(data, offset);
}

/// Read `dst.len()` bytes at `offset` into `dst`; the token is unchanged.
#[verifier::external_body]
pub fn read(Tracked(t): Tracked<&mut Mem>, dst: &mut [u8], offset: u64)
    requires
        valid(*old(t)),
        offset as int + dst@.len() <= old(t).bytes.len(),
    ensures
        final(dst)@ == model_read(*old(t), offset, old(dst)@.len() as u64).unwrap(),
        *final(t) == *old(t),
{
    crate::bridge::imp::read(dst, offset);
}

/// Grow by `additional_pages` pages (the IC system API's delta form); returns the old page count.
///
/// Clients that want an absolute size compute the delta from `size`; the [`write_read_on_page_zero`]
/// driver does exactly that. A subnet refusal (`u64::MAX` from the bridge) traps the canister rather
/// than letting clients continue with a token that no longer matches memory.
#[verifier::external_body]
pub fn grow(Tracked(t): Tracked<&mut Mem>, additional_pages: u64) -> (r: u64)
    requires
        valid(*old(t)),
        old(t).pages as int + additional_pages as int <= max_pages(),
    ensures
        r == old(t).pages,
        *final(t) == grow_to(
            *old(t),
            (old(t).pages as int + additional_pages as int) as u64,
        ).unwrap(),
{
    let old_pages = crate::bridge::imp::grow(additional_pages);
    if old_pages == u64::MAX {
        panic!("stable64_grow was refused; aborting instead of keeping a stale token");
    }
    old_pages
}

/// Client: write `data` at `offset`, then read the same range into `dst` and return it.
///
/// This is the v1 acceptance surface: the bytes read back are exactly the bytes written while the
/// token's meaning is preserved.
pub fn write_then_read(
    Tracked(t): Tracked<&mut Mem>,
    data: &[u8],
    offset: u64,
    dst: &mut [u8],
)
    requires
        valid(*old(t)),
        offset as int + data@.len() <= old(t).bytes.len(),
        data@.len() == dst@.len(),
    ensures
        forall |i: int| 0 <= i < data@.len() ==> #[trigger] final(dst)@[i] == data@[i],
        *final(t) == model_write(*old(t), offset, data@).unwrap(),
{
    write(Tracked(&mut *t), data, offset);
    read(Tracked(&mut *t), dst, offset);
    assert forall |i: int| 0 <= i < data@.len() implies #[trigger] final(dst)@[i] == data@[i] by {
        let ghost written = model_write(*old(t), offset, data@).unwrap();
        crate::stable64::write_read_back(*old(t), offset, data@, i);
        assert(written.bytes[offset as int + i] == data@[i]);
    }
}

}
