# Verus release upgrade checklist

The pinned release is part of the project's trust story. Upgrading it is a reviewed change, not a
lockfile bump.

1. **Pin a candidate release and its matching `vstd`.** Keep the 14-day publish-age rule; record
   the release tag, commit, asset, size and SHA-256.
2. **Provision it.** Add `.tools/verus-<release>`, a `scripts/verus-<release>` launcher, and update
   the pins inside `scripts/setup-verus-stack.sh` (URL, size, SHA-256). Re-run the setup script from
   a clean `.tools/` to prove it is reproducible.
3. **Re-run the gate-1 discriminator.** `--target` is not a documented Verus option; confirm that
   `cargo verus verify --target wasm32-unknown-unknown` still honors `cfg(target_arch = "wasm32")`
   using the out-of-tree crate described in `docs/evidence/2026-11-09-gate-wasm.md`.
4. **Replay proofs.** `cargo verus verify -p <crate> --features verus` for native and, for affected
   crates, with `--target wasm32-unknown-unknown`; record VC counts and any changed root.
5. **Diff trust and evidence.** Compare `trusted.json` and the proof inventory against the previous
   tag. Any new trusted site is a review decision, not a note.
6. **Re-run mutation controls.** An accepted mutant is a specification gap; do not carry the
   previous tag's pass forward.
7. **Update claims.** Refresh the claim paragraphs in `docs/charter.md`, `README.md` and the dated
   evidence record; cut a new `v0.y.z` tag.
8. **Keep history.** The previous tag's evidence stays as-is; an upgrade never edits an older
   record.
