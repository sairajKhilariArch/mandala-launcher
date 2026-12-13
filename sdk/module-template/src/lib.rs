//! Minimal Mandala module template.
//!
//! Copy this crate, rename `app-example` to `app-<yourid>`, implement
//! `Module`, and publish. See `docs/MODULE_SDK.md` and `docs/module-store.md`.

use mandala_module_api::{declare_module, Module, ModuleContext, ModuleReply};

#[derive(Default)]
pub struct Example {}

impl Example {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Module for Example {
    fn id(&self) -> &'static str {
        "app-example"
    }

    fn name(&self) -> &'static str {
        "Example"
    }

    fn init(&mut self, _ctx: &ModuleContext) -> Result<(), String> {
        Ok(())
    }

    fn handle(&mut self, action: &str, payload: &str) -> ModuleReply {
        match action {
            "launch" => ModuleReply::ok("Hello from Example module."),
            other => ModuleReply::err(format!("unknown action `{other}` (payload: {payload})")),
        }
    }
}

declare_module!(Example::new);

#[cfg(test)]
mod tests {
    use super::*;
    use mandala_module_api::Host;

    #[test]
    fn launch_returns_ok() {
        let mut m = Example::new();
        m.init(&ModuleContext {
            data_dir: "/tmp/mandala-example".into(),
            host: Host::detached("app-example"),
        })
        .unwrap();
        let r = m.handle("launch", "");
        assert!(r.ok);
        assert!(r.text.contains("Hello"));
    }

    #[test]
    fn unknown_action_errors() {
        let mut m = Example::new();
        assert!(!m.handle("nope", "").ok);
    }
}
