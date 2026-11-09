# Pinned Verus stack provisioning (2026-11-09)

Anchor timestamp: 2026-11-09 09:00:00 UTC+0900
Host: macOS arm64 (Darwin 25.x, Apple Silicon), git 2.50.1
Scope: provision the pinned Verus release and launcher before any crate exists. No proof beyond
a two-function smoke test was attempted; the four gates remain unrun.

## Pinned identities

| Item | Value |
| --- | --- |
| Verus release | `0.2026.10.18.7d82994` (tag `release/0.2026.10.18.7d82994`, commit `7d829946231d6413a398f6e4160cdfe951261dad`) |
| Release published | 2026-10-19T03:37:09Z |
| Asset | `verus-0.2026.10.18.7d82994-arm64-macos.zip` |
| Archive size | 451,327,093 bytes |
| Archive SHA-256 | `3fc56c58277b5f0999368f7b3a2b07ba4eb9ec2965454ce7a9f2769c0464d32b` |
| URL | https://github.com/verus-lang/verus/releases/download/release/0.2026.10.18.7d82994/verus-0.2026.10.18.7d82994-arm64-macos.zip |
| Install root | `.tools/verus-0.2026.10.18.7d82994` (ignored) |
| Extracted size | 1.4 GB (archive kept at `.tools/downloads`, 432 MB) |

## Installation

- `scripts/setup-verus-stack.sh` is idempotent: checks the extracted stack, downloads the pinned
  asset when missing, verifies exact size and SHA-256, extracts to the pinned directory. Re-running
  prints `pinned Verus stack already provisioned` and exits 0.
- The archive extracts a single `verus-arm64-macos/` directory whose binaries (`verus`,
  `cargo-verus`, `rust_verify`, `z3`, `vstd.vir`, `version.json`) sit at its root; there is no
  `bin/` subdirectory.
- `scripts/verus-0.2026.10.18` runs a command with the stack first on `PATH`, an isolated
  `CARGO_HOME` at `.tools/verus-0.2026.10.18.7d82994/cargo-home`, and
  `RUSTUP_TOOLCHAIN=1.99.1-aarch64-apple-darwin` (the toolchain the release reports as its build
  toolchain; it was already installed on this host). It fails closed when the stack is missing.

## Observed identities

- `verus --version` -> `Verus Version: 0.2026.10.18.7d82994, Profile: release, Platform: macos_aarch64, Toolchain: 1.99.1-aarch64-apple-darwin`
- `cargo --version` -> `cargo 1.99.1 (5f94df478 2026-08-27)`
- `rustc --version` -> `rustc 1.99.1 (58cf8f9c3 2026-10-13)`
- `cargo verus --help` lists `new`, `fmt`, `toolchain`, `verify` subcommands.

## Smoke test (outside the repository)

`verus /tmp/verus_smoke.rs` on a `verus!` module with `fn add_one(x: u64) -> (r: u64) requires
x < u64::MAX ensures r == x + 1` reported `verification results:: 2 verified, 0 errors`.
A first version without the `requires` clause was rejected with `possible arithmetic
underflow/overflow`, so verification is live rather than silently skipped.

## Not run yet, and known constraints

- `cargo verus verify` on a real crate, the `vstd` crate pin (`0.0.0-2026-10-18-0147` is the
  expected match), the wasm target and async contracts are the four gates; none was attempted.
- `cargo-verus` has no `--version` flag; use `cargo verus --help` or `verus --version`.
- The launcher fixes the platform asset to arm64 macOS; other hosts need a different pinned asset
  and a matching toolchain, recorded as a setup change rather than improvised.
