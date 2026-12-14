# Mandala — Implementation Status

Evidence-based audit of the repository. Status levels: Not started / In development /
Implemented / Integrated / Tested / Verified / Complete.

Evidence commands (all pass on the current `main`):
- `cargo build --workspace`
- `cargo test --workspace` (16 suites, 0 failures: core 110, shell 16, sign 6,
  runtime 10, module-api 3, ui 2)
- `cargo clippy --workspace --all-targets` (no errors; 2 pre-existing style warnings)
- `mandala-shell --selftest` (0 modules on a clean home, 14 slots)

## Core platform (`mandala-core`)

| Component | Status | Evidence |
|---|---|---|
| Rust workspace core | Complete | `crates/mandala-core`; builds and tests pass |
| Unidirectional state machine (`Action`/`Effect`/`AppState`) | Tested | `core/src/state.rs`; 110 tests (core crate) |
| 15-slot matrix compose (`slots`) | Tested | `core/src/slots.rs` |
| Command grammar / fuzzy app search | Tested | `core/src/command.rs` |
| Theme engine (JSON parse + resolve) | Tested | `core/src/theme.rs`; 21 builtin manifests pass WCAG AA |
| IPC broker + ACL | Tested | `core/src/ipc_bus.rs` |
| Ed25519 signature verification | Tested | `core/src/crypto.rs`, `core/src/loader.rs` |
| SHA-256 integrity | Tested | store verify path |
| Catalog parse/validation | Tested | `core/src/catalog.rs` |
| Paths (Android/desktop home) | Implemented | `core/src/paths.rs` |
| Backup/restore of home tree | Tested | `core/src/backup.rs`; 2 tests |
| Assistant (Home AI) | Tested | `core/src/assistant.rs`; 6 tests |
| Data persistence across reinstall | Tested | `store.rs::data_dir_survives_reinstall` |
| Palette derivation (wallpaper) | Tested | `core/src/palette.rs` |

## UI (`mandala-ui` + Slint)

| Component | Status | Evidence |
|---|---|---|
| Slint tri-panel layout | Tested | `ui/main_window.slint` |
| Theme tokens + Scale | Complete | `ui/theme_tokens.slint`; `docs/design-system.md` |
| Responsive breakpoints | Tested | compact/medium/expanded |
| Store overlay + rows | Tested | `ui/main_window.slint`, `ui/src/lib.rs` |
| All Apps overlay + recent rows | Tested | recent-rows added |
| Theme switcher (OLED/next) | Tested | THEME buttons + `theme-changed` |
| Design system doc | Complete | `docs/design-system.md` |

## Runtime / security

| Component | Status | Evidence |
|---|---|---|
| Native cdylib module loader (`libloading`) | Tested | `core/src/loader.rs`; selftest loads modules |
| Capability ACL (in-process reference monitor) | Tested | `core/src/ipc_bus.rs` |
| Ed25519 + SHA-256 gate on load | Tested | loader + store |
| Wasmtime sandbox | In development | `crates/mandala-runtime`: Engine, compile, Sandbox, host funcs, dispatch hook, lifecycle entry, capabilities, memory limits, crash handling, run_module; 10 tests. `crates/mandala-shell/src/wasm_host.rs`: WasmHostDispatch (IPC bridge) + run_wasm_file; 3 tests |
| Process-per-module isolation | Not started | in-process by design; see `README_right_now.md` |

## Module store (`mandala-shell/src/store.rs`)

| Component | Status | Evidence |
|---|---|---|
| Catalog fetch + cache | Tested | `store.rs` tests |
| Download + size/SHA/ELF-ABI/Ed25519 verify | Tested | store tests |
| Atomic install (rename) | Tested | store tests |
| Uninstall (unload + remove .so/.sig) | Tested | `uninstall_removes_files` test |
| Refresh rows after install/uninstall | Tested | app.rs handler |
| Search, categories, progress callback | Tested | `search`, `categories`, `install_with_progress` in store.rs |
| Desktop registry (none published) | Verified | store reports "no registry" on desktop |

## Android integration

| Component | Status | Evidence |
|---|---|---|
| JNI bridge | Implemented | `shell/src/android.rs` |
| APK build pipeline | Implemented | `.github/workflows/release.yml` (android job) |
| Module install on device storage | In development | needs device smoke test |
| Trusted key provisioning on device | In development | setup step 2 in `docs/module-store.md` |
| System wallpaper via JNI | Implemented | `android.rs::set_wallpaper` |
| Notifications via JNI | Implemented | `android.rs::notify` (best-effort) |

## Developer ecosystem

| Component | Status | Evidence |
|---|---|---|
| Module API crate | Implemented | `crates/mandala-module-api` |
| Signing tool | Tested | `tools/mandala-sign` (6 tests) |
| Module release workflow | Implemented | modules ship from their own `mod/<id>` branches (no module.yml in this repo) |
| SDK / docs / templates | Tested | `sdk/module-template` builds + tests; `docs/MODULE_SDK.md` |

## Core applications (14 module slots)

| Slot | Module | Status |
|---|---|---|
| A1 Terminal | app-terminal | Implemented |
| A2 Notes | app-notes | Implemented |
| A3 App Drawer | builtin search | Complete |
| A4 Chat | app-chat | Implemented |
| A5 AI | app-ai | Implemented |
| B1 Weather | app-weather | Implemented |
| B2 RSS | app-rss | Implemented |
| B3 Tasks | app-tasks | Implemented |
| B4 Reader | app-reader | Implemented |
| B5 Gallery | app-gallery | Implemented |
| C1 2FA | app-aegis | Implemented |
| C2 Vault | app-vault | Implemented |
| C3 LocalSend | app-localsend | Implemented |
| C5 Camera | app-camera | Implemented |

Note: modules live on `mod/<id>` branches and are installed from the store;
`main` ships the shell only.

## Themes and personalization

| Component | Status | Evidence |
|---|---|---|
| 21 builtin theme manifests | Tested | WCAG AA test |
| Wallpaper-derived palette | Tested | `palette.rs` tests |
| Theme switcher UI | Tested | OLED/next buttons |
| Light/dark/custom accents | Implemented | theme manifests |
| Icon packs / profiles | Not started | |

## Monitoring and performance

| Component | Status | Evidence |
|---|---|---|
| Perf tool | Implemented | `tools/mandala-perf` |
| Cold boot / RSS targets | Tested | `docs/performance.md`; `mandala-perf` runs (0.38 ms engine cold start, 129 us module discovery) |
| Crash reporting / logging | Tested | env_logger; panic hook writes `<home>/crash.log` (`install_crash_handler`); CPU ticks + RSS parsing in `sys.rs` (2 tests) |

## CI/CD

| Component | Status | Evidence |
|---|---|---|
| Desktop CI (test+build+package) | Implemented | `.github/workflows/rust.yml` |
| Release workflow (tag) | Implemented | `.github/workflows/release.yml` |
| Module release workflow | Implemented | modules ship from their own `mod/<id>` branches (no module.yml in this repo) |
| Android APK build | Implemented | release.yml android job |

## Known gaps

- Wasmtime sandbox: host funcs, dispatch bridge, lifecycle entry, capabilities, fuel/crash handling; 10 runtime + 3 shell tests. `wasm32-unknown-unknown` target installed (rustup); runtime compiles and runs wasm modules (verified by tests). Windows fuel-abort limitation remains: wasmtime fuel exhaustion aborts the process on Windows; handled as trapped flag where possible, but robust isolation needs a separate process or target support.
- Android device smoke test not run.
- Trusted key provisioning on device not verified.
- SDK templates and manifest spec now exist; signing tooling already in `tools/mandala-sign`.
- Recents not persisted (in-memory only).
- Icon packs, user profiles, saved workspaces not started.
- AI is a client to an OpenAI-compatible endpoint; local models deferred (no on-device inference runtime in scope).

## Next verification steps

1. Run `scripts/dev-setup.sh` and launch with a module to verify install+launch.
2. Device smoke test on Android: trusted key, module install, uninstall.
3. Add persistence for recents if needed.
4. Track each phase in `MASTER_ROADMAP.md`.
