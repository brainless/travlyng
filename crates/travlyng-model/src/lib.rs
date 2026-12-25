//! Serde types for the YAML files in `data/` and the loader.
//!
//! The schema is settled (Epic 002, Scope 4; see `data/README.md`). Fields are still
//! optional or defaulted so that one file can report many problems: the validator, not
//! serde, decides what is required and reports unknown fields.
//! The raw YAML value of each file is kept next to the typed data so that generic
//! checks (source id references anywhere in the tree, unknown fields) can run.

mod loader;
mod types;

pub use loader::{Item, LoadError, Loaded, load};
pub use types::*;
