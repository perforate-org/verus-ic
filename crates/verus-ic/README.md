# verus-ic

Verus-verified, reusable primitives for Internet Computer stable memory and canister boundaries.

Checkpoint `v0.1.0` contains:

- the proved Stable64 model (write frame/read-back, delta growth with zero-fill and rejection);
- a trusted `ic0` bridge with a host mock backend;
- the verified guard (`token::StableMemory`) that threads a tracked memory token through the
  bridge, with aligned `u32` word access; it is the same code in release and verification builds;
- proof, host-test, PocketIC and mutation evidence with explicit trust cards.

Read first:

- consumer guide: [`docs/consumer-guide.md`](../../docs/consumer-guide.md)
- v1 claim and non-claims: [`docs/evidence/2026-11-09-v1-claim.md`](../../docs/evidence/2026-11-09-v1-claim.md)
- trust ledger: [`docs/trust-ledger.md`](../../docs/trust-ledger.md)

Not published to crates.io; consume by git tag. The API is experimental.
