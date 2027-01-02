//! The Kemloop app's link to the Rust core.
//!
//! Everything the Flutter app calls lives in [`api`]; `flutter_rust_bridge`
//! generates the Dart side (`app/lib/src/rust/`) and the glue in
//! `frb_generated.rs` from it. Regenerate both with
//! `flutter_rust_bridge_codegen generate` in `app/` after changing [`api`].
//! The logic itself stays in the core crates (`client-core`, `pq-crypto`);
//! this crate only adapts it to what a screen needs.

pub mod api;
pub mod background;
mod contacts;
mod files;
mod firewall;
#[allow(clippy::all, missing_docs, unused_qualifications)]
mod frb_generated;
mod history;
mod journal;
pub mod outside;
mod runtime;
