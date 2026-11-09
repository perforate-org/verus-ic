# Gate 3: proved unsafe byte-copy helper and trusted-site comparison (2026-11-09)

Anchor timestamp: 2026-11-09 10:20:00 UTC+0900
Question: can Verus prove the pointer/aliasing glue that Creusot had to trust, and how many trusted
sites does that need?

## Helper

`crates/verus-ic/src/gateway.rs` (compiled only with `--features verus`) defines:

```rust
pub unsafe fn copy_bytes<const N: usize>(
    src: *const [u8; N],
    Tracked(src_perm): Tracked<&PointsTo<[u8; N]>>,
    dst: *mut [u8; N],
    Tracked(dst_perm): Tracked<&mut PointsTo<[u8; N]>>,
)
    requires src_perm.ptr() == src, src_perm.is_init(),
             dst_perm.ptr() == dst, dst_perm.is_init(),
    ensures  final(dst_perm).ptr() == dst, final(dst_perm).is_init(),
             final(dst_perm).value() == src_perm.value(),
{
    let block: [u8; N] = *ptr_ref(src, Tracked(src_perm));
    ptr_mut_write(dst, Tracked(dst_perm), block);
}
```

`PointsTo` is an exclusive, linear permission. The function has access to exactly the two blocks
named by its permissions, so every other byte is untouched: the frame property follows from the
permission discipline, not from a heap-separation SMT clause.

## Verification results

| Command | Result |
| --- | --- |
| `cargo verus verify -p verus-ic --features verus` (native) | `13 verified, 0 errors`, exit 0 |
| `... --target wasm32-unknown-unknown` | `13 verified, 0 errors`, exit 0 |
| `cargo check --workspace` (default features; gateway compiled out) | pass |
| `cargo test -p verus-ic` | 2 passed |
| `cargo fmt --all -- --check` | pass |

## Trusted-site comparison

| Boundary | creusot-ic baseline | verus-ic after gate 3 |
| --- | --- | --- |
| Pointer/byte-copy glue (`unsafe` operations) | Not verifiable; Creusot rejects unsafe operations, so the gateway's glue was outside the proofs | **Proved**; `copy_bytes` has 0 trusted declarations |
| Verifier trust annotations in the crate | `#[trusted]` declarations on the gateway (5 semantic + 3 guard) and 6 on the map facade | **0** `assume` / `external_body` / `external_fn_specification` / `uninterp` / `axiom` in `crates/verus-ic/src` |
| IC system API boundary | Same boundary, expressed as trusted declarations | 4 documented trust cards in `docs/trust-ledger.md`; not yet machine-linked to the model |
| Runtime conformance | PocketIC suites against hash-bound wasm | None yet (planned runtime fixture) |

This is a class comparison, not parity: gate 3 proves one fixed-size block copy, not creusot-ic's
full scoped gateway with cursor and re-entry guard. It establishes that the glue class is provable
and costs zero trusted declarations; building the full gateway remains Stable64 v1 work.

## Findings

- Tracked parameters destructured in the signature (`Tracked(perm): Tracked<&mut PointsTo<_>>`)
  are plain references inside the body; passing them on requires re-wrapping as `Tracked(perm)`.
- The release's mutable-reference semantics require `old(...)` or `final(...)` for `&mut`
  parameters in postconditions; the first draft was rejected with "to dereference a mutable
  reference parameter in a postcondition, disambiguate by wrapping it in either `old` or `final`".
- `PointsTo` is sized-only, so the helper uses fixed-size array blocks (`[u8; N]`) rather than
  `[u8]` slices. The shipped gateway will therefore stage fixed-size chunks, or need per-element
  permissions; that choice belongs to Stable64 v1.

## Decision

Gate 3 passes for the byte-copy class: the helper is proved natively and for wasm, and it adds no
trusted annotation. The remaining trust is the named `ic0` boundary, unchanged from gate 2. Gate 4
(sync core plus async handler) is next.
