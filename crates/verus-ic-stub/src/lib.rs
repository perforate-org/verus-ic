//! No-op stand-ins for the Verus macros used by `verus-ic`.
//!
//! `verus-ic` builds either
//!
//! - with `--features verus`: the real macros come from `vstd` and the crate is verified by the
//!   pinned Verus release; or
//! - with default features: these macros erase specification and proof code so an ordinary
//!   `cargo build` needs no Verus toolchain and no `vstd`.
//!
//! The stubs accept arbitrary token trees because specification syntax is not Rust; `verus!`
//! erases the whole block, and `verus_spec` returns the executable item unchanged.

use proc_macro::TokenStream;

/// Erases a `verus! { ... }` block (specification and proof items) outside Verus builds.
#[proc_macro]
pub fn verus(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}

/// Returns the executable item unchanged; its specification tokens are dropped.
#[proc_macro_attribute]
pub fn verus_spec(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

/// Erases a statement-position `proof! { ... }` block.
#[proc_macro]
pub fn proof(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}

/// Erases a statement-position `proof_decl! { ... }` block.
#[proc_macro]
pub fn proof_decl(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}
