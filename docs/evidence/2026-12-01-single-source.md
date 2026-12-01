# One source for release and verification builds (2026-12-01)

Scope: the build model of every crate in this workspace, the guard API, and the Verus stack
scripts. Builds on the single-live-guard change (`2026-11-23-single-live-token.md`), which is part of
the same release. The API stays Stable64 v1, and the `v0.1.0` tag moves to the commit that carries this record.

## Problem

Release builds erased every `verus!` block through `verus-ic-stub`, so verified executable code did
not exist in the canister. Each verified function needed a hand-written plain mirror
(`client::write_read_on_page_zero`; in Gleaph, `verus-stable64`'s `plain::grow_to`), which the proof
did not cover and which could drift. The v0.1.0 claim had to say so: "the verified driver has not
run on the IC (the plain mirror has)". Consumers also needed a `verus` feature in every crate that
used the guard, and the guard did not exist at all outside verification builds.

Two smaller frictions came from the scripts: the stack lived in each checkout's `.tools/`, so every
git worktree needed its own 450 MB copy or a symlink, and this repository's setup script and launcher
only supported arm64 macOS (the launcher pinned `1.99.1-aarch64-apple-darwin`).

## Change

- `vstd` is a normal dependency. Its `verus!` and `verus_spec` macros keep executable code and erase
  specifications, proofs and ghost state when not verifying, so the same source is the canister code
  and the proved code. `verus-ic-stub`, the `verus` feature and `client.rs` are gone.
- `token::StableMemory` exists in every build. Its token field is ghost and erased, so the guard is
  zero-sized; its `Drop` is compiled everywhere (`#[cfg_attr(verus_keep_ghost, verifier::external)]`)
  and therefore runs in host tests. Specification-only imports sit under `cfg(verus_keep_ghost)`.
- Aligned word access: `stable64::le_u32` and `stable64::words` (memory as a `Seq<u32>`), with
  `StableMemory::read_word(i)` returning `words(mem@)[i]` and `write_word(i, v)` ensuring
  `words(mem@) == old.update(i, v)`. Consumers that lay structures out in words prove against a
  `Seq<u32>` without byte arithmetic.
- `ensure_pages` additionally promises that existing bytes and words are kept.
- `scripts/setup-verus-stack.sh` installs once per machine under
  `${VERUS_HOME:-${XDG_CACHE_HOME:-~/.cache}/verus}` for arm64 macOS and x86_64 Linux; the launcher
  looks there first and still accepts a per-checkout `.tools/` stack.

Rejected: a spec-stripping stub macro of our own. It would have to parse Verus syntax, which `vstd`'s
macros already do. Cost of the chosen route: `vstd` compiles in release builds (about 20 s on first
build, cached afterwards; it builds on stable Rust 1.100 and on the Gleaph nightly).

## Results

| Check | Result |
| --- | --- |
| `cargo verus verify --workspace` (native) | `verus-ic` 21, `verification-fixture` 5, `verus-ic-example-update` 2 verified, 0 errors |
| same with `--target wasm32-unknown-unknown` | same counts, 0 errors |
| `python3 scripts/mutation-controls.py` | 12 mutants (new: `read-word-wrong-byte-order`, `write-word-wrong-offset`, `write-word-drops-high-byte`), 12 rejected, baseline restored |
| `cargo test --workspace` | pass (`verus-ic` 7; the two client mirror tests left with the mirror) |
| PocketIC `roundtrip_growth_and_upgrade_keep_stable_memory` | pass; the runtime canister now calls the verified `token::write_read_on_page_zero` |
| runtime canister wasm (release) | 611,707 B at `v0.1.0`, 611,872 B now (+165 B, the live-guard flag) |

## Remaining trust

Unchanged from the single-live-guard record, except that the guard's `Drop` is now compiled and
exercised in host builds instead of being code-inspected only.

## Follow-up: the guard carries `valid` (2026-12-01)

Wiring Gleaph's `vector-core` to the guard showed that every operation required `valid(mem@)`,
so a client had to carry it, and a client that kept the guard in a struct with its own type
invariant was rejected by Verus (taking `&mut` of such a field needs `no_unwind` callees).
`StableMemory` now has the type invariant `valid(self.mem@)`: the effects and the verified methods
no longer require `valid`, the verified methods obtain it with `use_type_invariant`, and `pages()`
became a verified wrapper whose postcondition also states `valid(self@)`. `verus-ic` 22 verified
(the private `size` effect is new), 0 errors on both targets.

## Follow-up: `u32` slices (2026-12-01)

Names: the view is `stable64::u32s` (was `words`) and the single-element methods are `read_u32` /
`write_u32`, leaving room for other widths.

`read_u32s_into(i, dst)` and `write_u32s(i, src)` move runs of `u32`s with one stable-memory call
each, reading into and writing from the caller's slice with no allocation or intermediate copy.
Handing a `[u32]`'s memory to the byte-level system API is not expressible in vstd's pointer model,
so that step is a trusted pair of private effects (`read_u32s_raw`, `write_u32s_raw`) whose
contracts stay at the byte level: each element is the little-endian `u32` of its four bytes, and a
write writes `le_bytes(src)`. The public methods are verified on top: the result is the subrange,
or the splice, of the `u32` view (`le_bytes_round_trip`). The assumption is a little-endian target;
other targets fail to compile. `verus-ic` 26 verified, 0 errors; mutants for both wrappers and for
`le_bytes`'s byte order are rejected (15 of 15). A host test checks the byte image and a misaligned
read.
