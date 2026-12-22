//! Offline, seeded comparisons of decisions across card games.

mod belief;
mod catalog;
mod dice;
mod engine;
mod flags;
pub mod import;
#[cfg(not(target_arch = "wasm32"))]
mod lab;
#[cfg(not(target_arch = "wasm32"))]
pub mod learn;
mod list;
mod opening;
mod plans;
mod policy;
mod report;
mod request;
pub mod search;
mod selfplay;
mod study;
mod table;
pub mod tide;
pub use study::Study;
pub mod classic;
pub mod dive;
pub mod duel;
pub mod paired;
pub mod riptide;
mod state;
mod view;
#[cfg(target_arch = "wasm32")]
mod web;

use std::path::PathBuf;

/// Optional local benchmark input. No external data is packaged with the engine.
pub fn data_root() -> PathBuf {
    std::env::var_os("DECKAPOD_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data"))
}
