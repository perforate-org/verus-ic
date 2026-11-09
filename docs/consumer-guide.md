# Using verus-ic — v0.1.0 checkpoint

Status: **research checkpoint**, not a production dependency. The API is experimental, the crate is
not published to crates.io, and the claim covers exactly what
`docs/evidence/2026-11-09-v1-claim.md` lists. Consume it by git tag.

## What it is

A verified core for Internet Computer stable memory:

- a proved Stable64 **model** (page count plus byte sequence, write frame/read-back, delta growth
  with zero-fill and rejection, addressability bound);
- a **trusted, tested bridge** to `ic0` on wasm and to a `Mutex<Vec<u8>>` mock on the host;
- a **token API** (`--features verus`) that threads a linear ghost token through the bridge and
  proves client behaviour;
- a **plain acceptance driver** for release builds (the dual-interface mirror of the verified
  driver);
- proof, host-test, PocketIC and mutation evidence, with every assumption in `docs/trust-ledger.md`.

## Dependency

```toml
# canister (release) build: no Verus, no vstd
verus-ic = { git = "https://github.com/perforate-org/verus-ic", tag = "v0.1.0" }
```

The repository is private; git access needs credentials. crates.io publication is deferred.

Building for the canister target:

```sh
cargo build --target wasm32-unknown-unknown --release
```

Host builds (tests, mocks) are supported for the plain API and host tests.

## Plain API (any Rust canister)

```rust
use verus_ic::bridge::{stable64_grow, stable64_read, stable64_size, stable64_write};

let pages = stable64_size();                 // current 64 KiB pages
let old = stable64_grow(1);                  // DELTA: add one page; returns old page count
assert_ne!(old, u64::MAX, "grow refused");   // u64::MAX is the IC's -1; check before proceeding
let mut buf = [0u8; 4];
stable64_read(&mut buf, 0);                  // byte offset, in-bounds only
stable64_write(&[1, 2, 3, 4], 0);
```

Rules:

- `grow` takes a **delta**, matching `ic0.stable64_grow`. Compute `target - size()` for an absolute
  size. A refusal returns `u64::MAX`; the bridge does not abort, so check it.
- Reads and writes must be in bounds; the IC traps otherwise and the contract does not cover it.
- One page is 65,536 bytes; memory persists across upgrades.
- Stable memory must have a **single owner**: do not mix this bridge with another stable-memory
  library in the same canister.
- The plain driver `verus_ic::client::write_read_on_page_zero(data, dst)` requires equal lengths and
  at most 64 KiB; it grows to at least one page and aborts if growth is refused.

Handlers are thin: decode Candid, call the driver/API, return. Candid decoding and the async
executor are outside every claim.

## Verified API (`--features verus`)

Use the pinned toolchain (`.tools` stack, see `README.md`):

```toml
[features]
verus = ["verus-ic/verus", "dep:vstd"]

[dependencies]
verus-ic = { git = "https://github.com/perforate-org/verus-ic", tag = "v0.1.0" }
vstd = { version = "=0.0.0-2026-10-18-0147", optional = true }
```

```rust
use vstd::prelude::*;
use verus_ic::token;

verus! {

fn store_marker() {
    let (pages, Tracked(mut mem)) = token::open(());
    let target = if pages >= 1 { pages } else { 1 };
    let additional = target - pages;
    grow(Tracked(&mut mem), additional);          // aborts on refusal
    let mut read_back = [0u8; 4];
    token::write_then_read(Tracked(&mut mem), &[1u8, 2, 3, 4], 0, &mut read_back);
    assert(read_back@[0] == 1);
}

}
```

Rules:

- Thread the token linearly; every stable-memory effect goes through the token API. Do not call the
  plain bridge while holding a token, and do not let unverified code mutate stable memory behind it
  (the proofs stay true, but the token becomes stale).
- `open(())` observes the page count; content is opaque, so after an upgrade re-acquire the token and
  validate your own layout.
- `grow` is a delta; a refused grow traps rather than continuing.
- Preconditions (bounds, capacity, one-page driver bound) are proof obligations for your code, not
  runtime checks.

Verification:

```sh
bash scripts/setup-verus-stack.sh
bash scripts/verus-0.2026.10.18 cargo verus verify -p verus-ic --features verus
bash scripts/verus-0.2026.10.18 cargo verus verify -p verus-ic --features verus --target wasm32-unknown-unknown
```

Expected proof inventory: `verus-ic` 16 verified, `verification-fixture` 4 verified, 0 errors, on
both targets. `--target wasm32-unknown-unknown` is not documented by Verus but is exercised here
(gate 1).

## What you may rely on, and what you may not

Relied on (proved per target, relative to the contracts):

- model properties and client contracts listed in `docs/evidence/2026-11-09-v1-claim.md`.

Trusted (cards in `docs/trust-ledger.md`):

- the token mirrors live stable memory;
- the five `external_body` effect wrappers implement their contracts (wasm `ic0`; host backend
  trusted-and-tested);
- a grow satisfying the preconditions is granted (otherwise it traps);
- the `ic0` crate and vstd's raw-pointer model;
- no other stable-memory writer exists while a token is held.

Not claimed:

- the verified driver has **not** run on the IC (the runtime fixture exercised the plain mirror);
- Candid decoding, the async executor, Wasm semantics, `ic-stable-structures`, map facade,
  capacity/resource limits, trap behaviour, multi-owner layouts;
- byte-for-byte upgrade persistence beyond the one fixture scenario.

## Evidence and reproduction

| Artifact | Where |
| --- | --- |
| Design | `docs/design/stable64-v1.md` |
| Claim | `docs/evidence/2026-11-09-v1-claim.md` |
| Proof/gate evidence | `docs/evidence/2026-11-09-*.md` |
| Proof audit after the grow defect | `docs/evidence/2026-11-09-proof-audit.md` |
| Trust cards | `docs/trust-ledger.md` |
| Runtime fixture | `fixtures/runtime` (one serial PocketIC test) |
| Mutation controls | `scripts/mutation-controls.py` |

## Versioning

`v0.1.0` is a **checkpoint tag**, not a stability promise: the token API may change, and claims are
tied to the pinned Verus release and to the trust cards in the tree. Upgrade the Verus release only
through `docs/upgrade-checklist.md`.
