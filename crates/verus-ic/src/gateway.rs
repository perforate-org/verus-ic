//! Verified unsafe byte-copy gateway (gate 3).
//!
//! This module exists to answer the gate-3 question: can Verus prove the pointer/aliasing glue that
//! Creusot had to trust? It is compiled only with `--features verus` and is the verification-facing
//! precursor of the shipped gateway; the shipped form arrives with Stable64 v1.
//!
//! The helper copies one fixed-size byte block between two buffers, each guarded by an exclusive
//! `PointsTo` permission. Because the function holds only those permissions and they are linear,
//! every other byte in memory is provably untouched: the frame property is the permission
//! discipline rather than an SMT clause.

#[cfg(feature = "verus")]
#[allow(unused_imports)]
use vstd::prelude::*;
#[cfg(feature = "verus")]
#[allow(unused_imports)]
use vstd::raw_ptr::*;

#[cfg(feature = "verus")]
verus! {

/// Copy one `N`-byte block from `src` to `dst` under exclusive permissions.
///
/// Trusted sites: none. The only assumptions are the permission preconditions written on the
/// signature; the body is verified.
pub unsafe fn copy_bytes<const N: usize>(
    src: *const [u8; N],
    Tracked(src_perm): Tracked<&PointsTo<[u8; N]>>,
    dst: *mut [u8; N],
    Tracked(dst_perm): Tracked<&mut PointsTo<[u8; N]>>,
)
    requires
        src_perm.ptr() == src,
        src_perm.is_init(),
        dst_perm.ptr() == dst,
        dst_perm.is_init(),
    ensures
        final(dst_perm).ptr() == dst,
        final(dst_perm).is_init(),
        final(dst_perm).value() == src_perm.value(),
{
    let block: [u8; N] = *ptr_ref(src, Tracked(src_perm));
    ptr_mut_write(dst, Tracked(dst_perm), block);
}

}
