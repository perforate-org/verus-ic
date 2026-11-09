# Mutation controls (2026-11-09)

Anchor timestamp: 2026-11-09 10:40:00 UTC+0900
Question: does every covered contract clause actually constrain the implementation, or can a
targeted bug pass verification (a vacuously true specification)?

## Adopted control: targeted manual matrix

`scripts/mutation-controls.py` plants one mutant per covered clause, runs the pinned Verus release,
requires a rejection, restores the file in a `finally` block, and re-runs a green baseline at the
end. Observed output (2026-11-09):

```
baseline verus-ic: exit 0
baseline verus-ic-example-update: exit 0

| mutant | result | first error |
| page-bytes-wrong-constant  | REJECTED | error: postcondition not satisfied |
| stable64-write-drops-data  | REJECTED | error: postcondition not satisfied |
| gateway-writes-zeros       | REJECTED | error: postcondition not satisfied |
| add-one-always-some        | REJECTED | error: possible arithmetic underflow/overflow |
| async-returns-input        | REJECTED | error: postcondition not satisfied |
restored verus-ic: exit 0
restored verus-ic-example-update: exit 0
```

Covered clauses: `page_bytes`'s postcondition; the Stable64 `write` model through
`write_read_back`/`write_then_read_roundtrip`; `gateway::copy_bytes`'s postcondition;
`add_one_checked`'s both-branch contract; `add_one_async`'s contract.

Nuance recorded rather than smoothed over: `add-one-always-some` is rejected by the arithmetic
overflow check before the postcondition is considered. It is still a rejection, but it does not
prove that the `x == u64::MAX ==> None` clause is the one doing the work; the clause is exercised
by the `add_one_checked` baseline proof.

Not covered by this matrix: `grow` prefix/zero-fill/rejection lemmas, the `read` inline bounds, and
the `valid` predicate. They are proved, but no mutant targets them yet.

## Tool evaluation: `cargo-verus-mutants` 0.3.2

- `cargo verus-mutants --version` reports supported Verus releases `0.2026.07.18.3a4d30b` and
  `0.2026.08.30.b432e82`; the project pins `0.2026.10.18.7d82994`.
- `cargo verus-mutants list` succeeds on this workspace but discovers only **2** automatic mutants
  (`verus-ic::copy_bytes` and `verification-fixture::bytes_for_two_pages`), both inside `verus!`
  blocks. The project's public attribute-style functions (`#[verus_spec]`) are not inventoried.
- `cargo verus-mutants run --limit 1` fails before any mutant: the baseline calls
  `cargo verus build -p verification-fixture` **without** `--features verus`, so `verus-ic` builds
  its default (stub) path and the Verus driver cannot find `vstd`:
  `The verus_builtin crate was not imported but it is necessary to run Verus`.
  `run --help` exposes no feature-selection option; `.verus-mutants.toml` manual mutants were not
  pursued in this checkpoint.

Consequence: the tool is not adopted as the gate for this checkpoint. The manual matrix is the
control, and the tool is recorded as an evaluation item to revisit if it gains feature selection or
attribute-style inventories.

## Decision

Mutation controls pass for the covered clauses: no covered clause was shown vacuous. The uncovered
model lemmas and the tool gap are recorded above as follow-up work.
