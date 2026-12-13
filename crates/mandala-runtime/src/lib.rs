//! Wasmtime-based sandboxed runtime for Mandala modules (Phase 6).
//!
//! Provides an engine, compilation, sandboxed execution with fuel limits,
//! host functions, and capability grants. This is the runtime foundation;
//! full module migration happens in later steps.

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
    #[error("capability denied: {0}")]
    Capability(String),
}

/// State held in the wasmtime Store for a module instance.
#[derive(Default, Clone)]
pub struct HostState {
    /// Capability grant: target ids this module may reach.
    pub allowed_targets: Vec<i32>,
    /// Whether the module exhausted fuel (timeout).
    pub timed_out: bool,
}

/// A Mandala runtime instance. Owns the wasmtime engine.
pub struct Runtime {
    engine: Engine,
}

impl Runtime {
    pub fn new() -> Result<Self, RuntimeError> {
        let mut config = Config::new();
        config.consume_fuel(true);
        let engine = Engine::new(&config).map_err(|e| RuntimeError::Compile(e.to_string()))?;
        Ok(Self { engine })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Compile a WebAssembly module from bytes or WAT text.
    pub fn compile(&self, src: &[u8]) -> Result<Module, RuntimeError> {
        Module::new(&self.engine, src).map_err(|e| RuntimeError::Compile(e.to_string()))
    }

    /// Create a linker with host functions registered for the given capabilities.
    pub fn linker(&self, state: HostState) -> Result<Linker<HostState>, RuntimeError> {
        let mut linker = Linker::new(&self.engine);
        // host_log(value: i32) -> ()
        linker
            .func_wrap("host", "log", |caller: Caller<'_, HostState>, v: i32| {
                let _ = (caller, v);
            })
            .map_err(|e| RuntimeError::Compile(e.to_string()))?;
        // host_allowed(target: i32) -> i32  (capability check)
        linker
            .func_wrap(
                "host",
                "allowed",
                |caller: Caller<'_, HostState>, target: i32| -> i32 {
                    if caller.data().allowed_targets.contains(&target) {
                        1
                    } else {
                        0
                    }
                },
            )
            .map_err(|e| RuntimeError::Compile(e.to_string()))?;
        Ok(linker)
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new().expect("runtime init")
    }
}

/// A sandboxed execution context.
pub struct Sandbox {
    store: Store<HostState>,
}

impl Sandbox {
    pub fn new(runtime: &Runtime, state: HostState, fuel: u64) -> Result<Self, RuntimeError> {
        let mut store = Store::new(runtime.engine(), state);
        store
            .set_fuel(fuel)
            .map_err(|e| RuntimeError::Limit(e.to_string()))?;
        Ok(Self { store })
    }

    pub fn store_mut(&mut self) -> &mut Store<HostState> {
        &mut self.store
    }
}

/// Run a compiled module with host functions and capabilities.
pub fn run_module(
    runtime: &Runtime,
    module: &Module,
    state: HostState,
    fuel: u64,
) -> Result<HostState, RuntimeError> {
    let mut linker = runtime.linker(state.clone())?;
    let mut sandbox = Sandbox::new(runtime, state, fuel)?;
    let instance = linker
        .instantiate(&mut sandbox.store, module)
        .map_err(|e| RuntimeError::Instantiate(e.to_string()))?;
    if let Some(f) = instance.get_func(&mut sandbox.store, "_start") {
        match f.call(&mut sandbox.store, &[], &mut []) {
            Ok(()) => {}
            Err(e) => {
                // Fuel exhaustion surfaces as a trap; record timeout.
                if e.to_string().contains("fuel") {
                    sandbox.store.data_mut().timed_out = true;
                } else {
                    return Err(RuntimeError::Call(e.to_string()));
                }
            }
        }
    } else if let Some(f) = instance.get_func(&mut sandbox.store, "main") {
        match f.call(&mut sandbox.store, &[], &mut []) {
            Ok(()) => {}
            Err(e) => {
                if e.to_string().contains("fuel") {
                    sandbox.store.data_mut().timed_out = true;
                } else {
                    return Err(RuntimeError::Call(e.to_string()));
                }
            }
        }
    }
    Ok(sandbox.store.into_data())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_WASM: &[u8] = &[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];

    // WAT module that calls host::allowed(7) and traps if not allowed.
    const CAP_WAT: &str = r#"
        (module
          (import "host" "allowed" (func (param i32) (result i32)))
          (func (export "_start")
            i32.const 7
            call 0
            i32.const 1
            i32.ne
            if
              unreachable
            end)
        )
    "#;

    // WAT module that loops forever (fuel exhaustion).
    const LOOP_WAT: &str = r#"
        (module
          (func (export "_start")
            (loop $l
              br $l)
          )
        )
    "#;

    #[test]
    fn runtime_compiles_empty_module() {
        let rt = Runtime::new().unwrap();
        let m = rt.compile(EMPTY_WASM).unwrap();
        assert_eq!(m.imports().count(), 0);
    }

    #[test]
    fn runtime_rejects_garbage() {
        let rt = Runtime::new().unwrap();
        assert!(rt.compile(b"not wasm").is_err());
    }

    #[test]
    fn capability_granted_runs() {
        let rt = Runtime::default();
        let m = rt.compile(CAP_WAT.as_bytes()).unwrap();
        let state = HostState {
            allowed_targets: vec![7],
            ..Default::default()
        };
        let out = run_module(&rt, &m, state, 10_000).unwrap();
        assert!(!out.timed_out);
    }

    #[test]
    fn capability_denied_traps() {
        let rt = Runtime::default();
        let m = rt.compile(CAP_WAT.as_bytes()).unwrap();
        let state = HostState {
            allowed_targets: vec![],
            ..Default::default()
        };
        let res = run_module(&rt, &m, state, 10_000);
        assert!(res.is_err());
    }

    #[test]
    fn fuel_exhaustion_sets_timeout() {
        let rt = Runtime::default();
        let m = rt.compile(LOOP_WAT.as_bytes()).unwrap();
        let state = HostState::default();
        let out = run_module(&rt, &m, state, 100).unwrap();
        assert!(out.timed_out);
    }

    #[test]
    fn sandbox_fuel_budget() {
        let rt = Runtime::default();
        let mut s = Sandbox::new(&rt, HostState::default(), 500).unwrap();
        assert!(s.store_mut().get_fuel().unwrap_or(0) > 0);
    }
}
