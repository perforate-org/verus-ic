# Use cases: what a user can do with verus-ic

Status: definition, 2026-11-09. Companion to [charter.md](charter.md) §4.

verus-ic has three kinds of value, in one sentence each:

1. **Use it without Verus**: depend on the crate and call proved stable-memory primitives from
   ordinary Rust; specs erase and `vstd` is not needed in the release build.
2. **Use it with Verus**: reference its specification functions and lemmas from your own proofs
   instead of defining IC byte semantics again.
3. **Cite it in review**: read `trusted.json` and the proof inventory to see exactly what the
   guarantees rest on, and diff them between versions.

## User profiles

### A. Ordinary canister developer (no Verus background)

Adds `verus-ic` as a normal dependency and uses proved stable-memory primitives.

```rust
// Target API sketch; names are not final.
verus_ic::stable64::write_range(&mut mem, offset, &bytes)?; // in-bounds checked by contract
let n = verus_ic::stable64::read_into(&mut mem, offset, &mut buf)?;
```

What they get:

- no hand-written `unsafe` byte copying, range checks or page arithmetic;
- documented contracts backed by proofs: only the requested interval changes, a failed `grow`
  preserves state, a successful `grow` adds zero-filled pages;
- ordinary Rust source; no proof obligation on their side.

What they still own: their data layout, their data-structure invariants, upgrade compatibility,
and their own tests.

### B. Verus user

Uses the crate's specs and lemmas as premises for their own contracts.

```rust
#[verus_spec(
    requires stable_mem_valid(mem),
    ensures  forall |i: int| 0 <= i < len ==> read_byte(mem, base + i) == expected[i],
)]
fn store_block(mem: &mut Mem, base: u64, expected: &[u8]) { /* their implementation */ }
```

What they get: a `Seq<u8>`-based Stable64 model plus frame / zero-fill / failure-preservation
lemmas, so they prove their own invariants instead of re-deriving IC semantics.

Requirement: consume the crate as a verified dependency at a pinned tag (the crate opts into
Verus verification; see charter §6).

### C. Reviewer, auditor or coding agent

- Reads `trusted.json` to see every assumed site (the `ic0` calls, SDK behaviour, the async/Candid
  handler) with the assumption, its dependents and its test.
- Diffs `trusted.json` between versions to detect when a new assumption entered the TCB.
- Runs the proof replay and the per-clause mutant matrix in CI: a change that breaks a contract
  fails like a failing test, and a vacuous clause shows up as an accepted mutant.
- Reproduces the evidence: pin a tag, run the recorded commands, compare the manifest.

### D. Other IC projects and researchers

- Cite the shared stable-memory semantics instead of re-modelling it.
- Build their own proofs on top of the primitives and lemmas.
- Not directly usable from non-Rust canisters; it is a Rust crate.

## Three concrete scenarios

| Goal | Provided by verus-ic | Still the user's job |
| --- | --- | --- |
| Keep a counter or small state in stable memory | Proved read/write/grow, failure preservation, interval frame | Layout design, upgrade compatibility, PocketIC tests |
| Prove an invariant of a ring buffer or log over stable bytes | Byte model and frame/zero-fill lemmas | Their data-structure invariant and proof |
| Gate agent-written changes in CI | Proof replay, mutant matrix, `trusted.json`, proved/trusted-and-tested/assumed labels | Reviewing the intent and accepting the TCB |

## What the user is trusting (and how it is labeled)

| Layer | Guarantee | Evidence |
| --- | --- | --- |
| Proved primitives | Contract holds for every input under the TCB | Verus proof replay at the pinned release |
| Trusted-and-tested sites | Assumption documented, dependent claims listed | Trust card plus a test for each assumed clause |
| Environment | Verus, pinned rustc, Z3, `vstd`, the consumer's handler | TCB section of each tag's evidence |

## What verus-ic does not provide

- Correctness of an entire canister: routing, authorization, Candid, async completion, resource
  sufficiency, trap behaviour.
- Proofs about `ic-stable-structures`, `ic0` or the IC implementation; those stay
  trusted-and-tested.
- wasm-target claims until the four-gate plan resolves target support.
- Abstract specifications of the user's own data structures.
- A replacement for tests or PocketIC; the trusted layer is still checked by tests.

## Related documents

- [charter.md](charter.md) — what the project is and what it brings.
- [prior-art.md](prior-art.md) — what already exists and how this differs.
- [../plans/0001-four-gates.md](../plans/0001-four-gates.md) — the first implementation slice.
