//! Wasmtime-based sandboxed runtime for Mandala modules (Phase 6, first skeleton).
//!
//! This crate is the first concrete step toward replacing the in-process
//! `libloading` native module loader with a sandboxed WebAssembly runtime.
//! It wraps `wasmtime` and exposes a small, testable surface:
//!
//! - [`Runtime`] owns a `wasmtime::Engine` and compiles modules.
//! - [`Sandbox`] runs a compiled module inside a `Store` with resource limits.
//! - Host functions are registered through [`HostFunctions`].
//!
//! Full module migration, capability grants, and crash/timeout handling are
//! later steps; this skeleton proves the dependency and the API shape.

use std::sync::Arc;
use wasmtime::*;

/// Errors produced by the runtime.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("compile error: {0}")]
    Compile(String),
    #[error("instantiate error: {0}")]
    Instantiate(String),
    #[error("call error: {0}")]
    Call(String),
    #[error("resource limit exceeded: {0}")]
    Limit(String),
}

/// A Mandala runtime instance. Owns the wasmtime engine.
pub struct Runtime {
    engine: Engine,
}

impl Runtime {
    pub fn new() -> Result<Self, RuntimeError> {
        let mut config = Config::new();
        // Enable fuel-based execution limits so a runaway module can be stopped.
        config.consume_fuel(true);
        let engine = Engine::new(&config).map_err(|e| RuntimeError::Compile(e.to_string()))?;
        Ok(Self { engine })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Compile a WebAssembly module from bytes.
    pub fn compile(&self, bytes: &[u8]) -> Result<Module, RuntimeError> {
        Module::new(&self.engine, bytes).map_err(|e| RuntimeError::Compile(e.to_string()))
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new().expect("runtime init")
    }
}
