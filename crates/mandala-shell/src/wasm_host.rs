//! Wasm runtime integration for Mandala (Phase 6).
//!
//! Bridges `mandala-runtime` to the IPC broker: a `WasmHostDispatch` implements
//! the runtime's `HostDispatch` trait and forwards `host.send` calls to the
//! ACL broker. Also provides a helper to load and run a `.wasm` module.
//!
//! Note: producing a `.wasm` module requires the `wasm32-unknown-unknown` (or
//! `wasm32-wasip1`) Rust target, which is now installed in this workspace.
//! The helper below is compiled and unit-tested for the dispatch path;
//! end-to-end execution requires a wasm binary produced out-of-band.

use mandala_core::ipc_bus::MicrokernelIpcBroker;
use mandala_runtime::{HostDispatch, HostState, Runtime, RuntimeError};
use std::sync::Arc;

/// Maps runtime integer targets/actions to brokered module ids/actions.
///
/// Convention (documented, stable):
/// - `target` is an index into `targets`; out-of-range targets are denied.
/// - `action` 0 -> "launch"; other values -> "action-{n}".
#[derive(Clone)]
pub struct WasmHostDispatch {
    pub sender: String,
    pub targets: Vec<String>,
    pub broker: Arc<MicrokernelIpcBroker>,
}

impl HostDispatch for WasmHostDispatch {
    fn send(&self, target: i32, action: i32) -> i32 {
        let idx = target as usize;
        if idx >= self.targets.len() {
            return 1; // SEND_ACL_DENIED
        }
        let target_id = &self.targets[idx];
        let action_str = if action == 0 {
            "launch".to_string()
        } else {
            format!("action-{action}")
        };
        let env = self
            .broker
            .envelope(&self.sender, target_id, &action_str, "");
        match self.broker.try_dispatch(env) {
            Ok(()) => 0,                                               // SEND_OK
            Err(mandala_core::MandalaError::AclViolation { .. }) => 1, // SEND_ACL_DENIED
            Err(_) => 2,                                               // SEND_QUEUE_FULL
        }
    }
}

/// Load and run a `.wasm` module from disk through the runtime.
///
/// Returns the resulting `HostState` (with trapped/timed_out flags) on success.
pub fn run_wasm_file(
    path: &std::path::Path,
    state: HostState,
    fuel: u64,
) -> Result<HostState, RuntimeError> {
    let bytes = std::fs::read(path).map_err(|e| RuntimeError::Compile(e.to_string()))?;
    let runtime = Runtime::default();
    let module = runtime.compile(&bytes)?;
    mandala_runtime::run_module(&runtime, &module, state, fuel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mandala_core::ipc_bus::AccessControlList;
    use std::sync::Arc;

    #[test]
    fn dispatch_denied_for_out_of_range_target() {
        let (broker, _rx) = MicrokernelIpcBroker::new(4, AccessControlList::default_policy());
        let d = WasmHostDispatch {
            sender: "wasm-mod".into(),
            targets: vec!["app-notes".into()],
            broker: Arc::new(broker),
        };
        assert_eq!(d.send(5, 0), 1);
    }

    #[test]
    fn dispatch_ok_for_allowed_route() {
        let mut acl = AccessControlList::new();
        acl.allow("wasm-mod", "app-notes");
        let (broker, _rx) = MicrokernelIpcBroker::new(4, acl);
        let d = WasmHostDispatch {
            sender: "wasm-mod".into(),
            targets: vec!["app-notes".into()],
            broker: Arc::new(broker),
        };
        assert_eq!(d.send(0, 0), 0);
    }

    #[test]
    fn dispatch_denied_by_acl() {
        let (broker, _rx) = MicrokernelIpcBroker::new(4, AccessControlList::new());
        let d = WasmHostDispatch {
            sender: "wasm-mod".into(),
            targets: vec!["app-notes".into()],
            broker: Arc::new(broker),
        };
        assert_eq!(d.send(0, 0), 1);
    }
}
