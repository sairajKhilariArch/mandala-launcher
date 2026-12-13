//! `mandala-core`: UI-agnostic host engine of the Mandala launcher.
//!
//! * [`ipc_bus`]  – ACL-enforcing message broker
//! * [`router`]   – async consumer that dispatches to modules
//! * [`scheduler`] – persisted one-shot alarms + background dispatcher
//! * [`loader`]   – Ed25519-verified dynamic module loading + process monitor
//! * [`crypto`]   – SHA-256 / Ed25519 helpers and trust store
//! * [`state`]    – pure UDF reducer (`Action -> Effect`)
//! * [`gesture`]  – thumb-zone gesture classifier
//! * [`command`]  – fuzzy search and command grammar
//! * [`assistant`] – Home AI: natural-language phrases -> commands
//! * [`slots`]    – the 15-slot tri-panel matrix
//! * [`theme`]    – JSON theme manifests and presets
//! * [`palette`]  – wallpaper -> accent palette derivation (pywal-style)
//! * [`paths`]    – on-disk layout
//! * [`sys`]      – process RSS introspection (performance budget)
//! * [`catalog`]  – module store registry format and validation

pub mod assistant;
pub mod backup;
pub mod catalog;
pub mod command;
pub mod crypto;
pub mod error;
pub mod gesture;
pub mod ipc_bus;
pub mod loader;
pub mod palette;
pub mod paths;
pub mod router;
pub mod scheduler;
pub mod slots;
pub mod state;
pub mod sys;
pub mod theme;

pub use error::{MandalaError, Result};
