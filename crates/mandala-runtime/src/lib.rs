//! Wasmtime-based sandboxed runtime for Mandala modules (Phase 6).
//!
//! Provides an engine, compilation, sandboxed execution with fuel + memory
//! limits, host functions, and capability grants.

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

/// Host-side dispatch hook for IPC. The shell wires this to the ACL broker.
pub trait HostDispatch: Send + Sync {
    /// Send a message to a target module. Returns 0 on success, 1 if denied.
    fn send(&self, target: i32, action: i32) -> i32;
}

/// State held in the wasmtime Store for a module instance.
#[derive(Clone)]
pub struct HostState {
    /// Capability grant: target ids this module may reach.
    pub allowed_targets: Vec<i32>,
    /// Optional IPC dispatch hook (wired to the ACL broker by the host).
    pub dispatch: Option<Arc<dyn HostDispatch>>,
    /// Resource limits (memory, tables, instances).
    pub limits: StoreLimits,
    /// Memory cap in bytes (enforced via limits).
    pub memory_cap: usize,
    /// Whether execution hit a fuel/timeout condition.
    pub timed_out: bool,
    /// Whether a trap occurred (crash).
    pub trapped: bool,
}

impl Default for HostState {
    fn default() -> Self {
        Self {
            allowed_targets: Vec::new(),
            dispatch: None,
            limits: StoreLimits::default(),
            memory_cap: 16 * 1024 * 1024,
            timed_out: false,
            trapped: false,
        }
    }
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

    /// Create a linker with host functions registered.
    pub fn linker(&self) -> Result<Linker<HostState>, RuntimeError> {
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
        // host_send(target: i32, action: i32) -> i32  (capability-gated IPC)
        linker
            .func_wrap(
                "host",
                "send",
                |caller: Caller<'_, HostState>, target: i32, action: i32| -> i32 {
                    if let Some(d) = &caller.data().dispatch {
                        d.send(target, action)
                    } else if caller.data().allowed_targets.contains(&target) {
                        0 // SEND_OK
                    } else {
                        1 // SEND_ACL_DENIED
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

/// A sandboxed execution context with fuel + memory limits.
pub struct Sandbox {
    store: Store<HostState>,
}

impl Sandbox {
    pub fn new(runtime: &Runtime, state: HostState, fuel: u64) -> Result<Self, RuntimeError> {
        let mut store = Store::new(runtime.engine(), state);
        store
            .set_fuel(fuel)
            .map_err(|e| RuntimeError::Limit(e.to_string()))?;
        // Enforce memory limits via the store's limiter.
        let cap = store.data().memory_cap;
        store.data_mut().limits = StoreLimitsBuilder::new().memory_size(cap).build();
        store.limiter(|s| &mut s.limits);
        Ok(Self { store })
    }

    pub fn store_mut(&mut self) -> &mut Store<HostState> {
        &mut self.store
    }
}

/// Run a compiled module with host functions and capabilities, calling the
/// named entry point (or `_start`/`main` when `entry` is `None`).
pub fn run_entry(
    runtime: &Runtime,
    module: &Module,
    state: HostState,
    fuel: u64,
    entry: Option<&str>,
) -> Result<HostState, RuntimeError> {
    let linker = runtime.linker()?;
    let mut sandbox = Sandbox::new(runtime, state, fuel)?;
    let instance = match linker.instantiate(&mut sandbox.store, module) {
        Ok(i) => i,
        Err(e) => return Err(RuntimeError::Instantiate(e.to_string())),
    };
    // Resolve the entry point.
    let func = match entry {
        Some(name) => instance.get_func(&mut sandbox.store, name),
        None => instance
            .get_func(&mut sandbox.store, "_start")
            .or_else(|| instance.get_func(&mut sandbox.store, "main")),
    };
    let call_result = match func {
        Some(f) => {
            let n = f.ty(&sandbox.store).results().len();
            let mut results = vec![wasmtime::Val::I32(0); n];
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                f.call(&mut sandbox.store, &[], &mut results)
            }))
            .unwrap_or_else(|_| Err(wasmtime::Error::msg("host panic during call")))
        }
        None => Ok(()),
    };
    match call_result {
        Ok(()) => {}
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("fuel") {
                sandbox.store.data_mut().timed_out = true;
            } else {
                sandbox.store.data_mut().trapped = true;
            }
        }
    }
    Ok(sandbox.store.into_data())
}

/// Run a compiled module with host functions and capabilities.
pub fn run_module(
    runtime: &Runtime,
    module: &Module,
    state: HostState,
    fuel: u64,
) -> Result<HostState, RuntimeError> {
    run_entry(runtime, module, state, fuel, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_WASM: &[u8] = &[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];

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

    const SEND_WAT: &str = r#"
        (module
          (import "host" "send" (func (param i32 i32) (result i32)))
          (func (export "_start")
            i32.const 5
            i32.const 1
            call 0
            drop)
        )
    "#;

    const MEM_WAT: &str = r#"
        (module
          (memory (export "mem") 1)
          (func (export "_start"))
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
        assert!(!out.timed_out && !out.trapped);
    }

    #[test]
    fn capability_denied_traps() {
        let rt = Runtime::default();
        let m = rt.compile(CAP_WAT.as_bytes()).unwrap();
        let state = HostState {
            allowed_targets: vec![],
            ..Default::default()
        };
        let out = run_module(&rt, &m, state, 10_000).unwrap();
        assert!(out.trapped);
    }

    #[test]
    fn send_capability_check() {
        let rt = Runtime::default();
        let m = rt.compile(SEND_WAT.as_bytes()).unwrap();
        // target 5 not allowed -> send returns denied but module ignores; no trap
        let state = HostState {
            allowed_targets: vec![],
            ..Default::default()
        };
        let out = run_module(&rt, &m, state, 10_000).unwrap();
        assert!(!out.trapped);
    }

    #[test]
    fn memory_cap_enforced() {
        let rt = Runtime::default();
        let m = rt.compile(MEM_WAT.as_bytes()).unwrap();
        let mut state = HostState::default();
        state.memory_cap = 1; // tiny cap
        state.limits = StoreLimitsBuilder::new().memory_size(1).build();
        let res = run_module(&rt, &m, state, 10_000);
        // memory minimum exceeds cap -> instantiation must fail
        assert!(res.is_err());
    }

    struct MockDispatch {
        allow: bool,
    }
    impl HostDispatch for MockDispatch {
        fn send(&self, _target: i32, _action: i32) -> i32 {
            if self.allow {
                0
            } else {
                1
            }
        }
    }

    const DISPATCH_WAT: &str = r#"
        (module
          (import "host" "send" (func (param i32 i32) (result i32)))
          (func (export "_start")
            i32.const 9
            i32.const 2
            call 0
            drop)
        )
    "#;

    #[test]
    fn dispatch_hook_used() {
        let rt = Runtime::default();
        let m = rt.compile(DISPATCH_WAT.as_bytes()).unwrap();
        let mut state = HostState::default();
        state.dispatch = Some(Arc::new(MockDispatch { allow: true }));
        let out = run_module(&rt, &m, state, 10_000).unwrap();
        assert!(!out.trapped);
    }

    const ENTRY_WAT: &str = r#"
        (module
          (func (export "run") (result i32)
            i32.const 42)
        )
    "#;

    #[test]
    fn run_entry_named() {
        let rt = Runtime::default();
        let m = rt.compile(ENTRY_WAT.as_bytes()).unwrap();
        let state = HostState::default();
        let out = run_entry(&rt, &m, state, 10_000, Some("run")).unwrap();
        assert!(!out.trapped && !out.timed_out);
    }

    #[test]
    fn dispatch_denied_sets_no_trap() {
        let rt = Runtime::default();
        let m = rt.compile(DISPATCH_WAT.as_bytes()).unwrap();
        let mut state = HostState::default();
        state.dispatch = Some(Arc::new(MockDispatch { allow: false }));
        let out = run_module(&rt, &m, state, 10_000).unwrap();
        assert!(!out.trapped);
    }

    #[test]
    fn sandbox_fuel_budget() {
        let rt = Runtime::default();
        let mut s = Sandbox::new(&rt, HostState::default(), 500).unwrap();
        assert!(s.store_mut().get_fuel().unwrap_or(0) > 0);
    }
}
