# Mandala Module SDK

Tools and templates for developing Mandala modules.

## Quick start

1. Copy `sdk/module-template/` to a new directory, e.g. `app-hello`.
2. Rename the crate in `Cargo.toml` (`name = "app-hello"`).
3. Rename the id in `src/lib.rs` (`"app-hello"` and the display name).
4. Implement `Module::handle` for your actions (`launch` is required).
5. Build: `cargo build --release`.
6. Sign and install with `mandala-sign` (see `docs/module-store.md`).

## Layout

- `module-template/` — minimal working module crate.
- See `docs/MODULE_SDK.md` for the manifest spec and host API.
- See `docs/module-store.md` for publishing and install flow.
