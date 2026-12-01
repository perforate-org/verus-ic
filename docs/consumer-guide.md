# Using verus-ic — v0.1.0 checkpoint

Status: **research checkpoint**, not a production dependency. The API is experimental, the crate is
not published to crates.io, and the claim covers exactly what
`docs/evidence/2026-11-09-v1-claim.md` lists. Consume it by git tag.

## What it is

A verified core for Internet Computer stable memory:

- a proved Stable64 **model** (page count plus byte sequence, write frame/read-back, delta growth
  with zero-fill and rejection, addressability bound);
- a **trusted, tested bridge** to `ic0` on wasm and to a `Mutex<Vec<u8>>` mock on the host;
- a **verified memory guard** (`--features verus`, `token::StableMemory`) that carries a linear
  ghost token, releases itself on drop, and proves client behaviour;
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
- `stable64_write` and `stable64_grow` trap while a verified guard (`token::StableMemory`) is live.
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
use verus_ic::token::StableMemory;

verus! {

fn store_marker() {
    let mut mem = StableMemory::open();         // traps if another guard is live
    mem.ensure_pages(1);                        // grows only if needed; aborts on refusal
    let mut read_back = [0u8; 4];
    mem.write_then_read(&[1u8, 2, 3, 4], 0, &mut read_back);
    assert(read_back@[0] == 1);
}                                               // guard released here (Drop)

}
```

`mem@` is the guard's model value (`stable64::Mem`); every operation's contract is stated against
it. The guard is zero-sized at run time.

Rules:

- **One guard at a time.** `StableMemory::open()` traps if a guard is already live; the guard is
  released when it goes out of scope, or earlier with `mem.close()` (verified code cannot call
  `core::mem::drop` in the pinned Verus release). A second `open` while a guard is live still
  verifies, but it never returns normally, so no claim is made about the code after it.
  `token::write_read_on_page_zero` opens its own guard, so do not call it while holding one.
- **Release before the message ends.** A guard that is leaked (`mem::forget`, or stored and never
  dropped) leaves the live flag set, and every later `open` or plain mutation traps until the next
  upgrade or reinstall. A trapped message rolls the flag back.
- Every stable-memory effect goes through the guard. While a guard is live, the plain
  `stable64_write` and `stable64_grow` trap (plain reads are allowed). Other stable-memory libraries
  are not checked: do not let them mutate stable memory behind the guard.
- `open()` observes nothing about content; after an upgrade, open a guard and validate your own
  layout. `mem.pages()` returns the page count.
- `grow` is a delta (`ensure_pages` takes an absolute target); a refused grow traps rather than
  continuing.
- Preconditions (bounds, capacity, one-page driver bound) are proof obligations for your code, not
  runtime checks.

Verification:

```sh
bash scripts/setup-verus-stack.sh
bash scripts/verus-0.2026.10.18 cargo verus verify -p verus-ic --features verus
bash scripts/verus-0.2026.10.18 cargo verus verify -p verus-ic --features verus --target wasm32-unknown-unknown
```

Expected proof inventory: `verus-ic` 18 verified, `verification-fixture` 5 verified, 0 errors, on
both targets. `--target wasm32-unknown-unknown` is not documented by Verus but is exercised here
(gate 1).

## What you may rely on, and what you may not

Relied on (proved per target, relative to the contracts):

- model properties and client contracts listed in `docs/evidence/2026-11-09-v1-claim.md`, with the guard
  API that replaced the token functions (`docs/evidence/2026-11-23-single-live-token.md`).

Trusted (cards in `docs/trust-ledger.md`):

- the guard's view mirrors live stable memory;
- the five `external_body` guard operations (`open`, `pages`, `read`, `write`, `grow`) implement
  their contracts, and `open` with the guard's `Drop` keeps at most one guard live (wasm `ic0`; host
  backend trusted-and-tested);
- a grow satisfying the preconditions is granted (otherwise it traps);
- the `ic0` crate and vstd's raw-pointer model;
- no stable-memory writer outside this crate exists while a guard is held (writes through this
  crate's plain bridge trap).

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
