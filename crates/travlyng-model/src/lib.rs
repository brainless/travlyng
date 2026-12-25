//! Serde types for the YAML files in `data/` and the loader.
//!
//! The schema is not settled yet (Epic 002, Scope 4), so every field is lenient:
//! optional or defaulted. The validator, not serde, decides what is required.
//! The raw YAML value of each file is kept next to the typed data so that generic
//! checks (source id references anywhere in the tree, unknown fields) can run.

mod loader;
mod types;

pub use loader::{Item, LoadError, Loaded, load};
pub use types::*;
