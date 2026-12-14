# Mandala — Master Roadmap

17 phases. Each phase: goal, dependency, tasks, acceptance criteria, testing
requirements, current status. Adapted to this repo's module-per-branch store model
(modules live on `mod/<id>` branches and install from the signed store).

## Phase dependency summary

| Phase | Depends on | Status |
|---|---|---|
| Baseline Preservation & audit (pre-phase) | — | Complete |
| 1 Core architecture | Baseline | Complete |
| 2 Application lifecycle | 1 | Tested |
| 3 IPC & security | 1 | Tested |
| 4 Launcher UI | 1 | Tested |
| 5 Module SDK | 2, 3 | Tested (template + docs) |
| 6 Runtime (Wasmtime) | 2, 3 | In development (host funcs, dispatch, lifecycle, caps, mem limits, crash handling, 10 tests) |
| 7 App Store | 2, 3, 4 | Tested (desktop); device pending |
| 8 Core applications | 5, 6, 7 | Implemented (desktop) |
| 9 Utilities & games | 8 | Not started |
| 10 Themes & personalization | 4 | Tested |
| 11 Platform integration | 1, 7 | In development (Android) |
| 12 Storage & AI | 2, 7 | Partial |
| 13 Monitoring | 1 | Partial |
| 14 Performance | 1 | In development |
| 15 Quality assurance | all | In development |
| 16 CI/CD | 15 | Implemented |
| 17 Release readiness | 16 | In development |

## Baseline — Preservation and audit (pre-phase, not counted in the 17)

Goal: protect existing work and establish a baseline.
Dependency: —.
Status: Complete.
Tasks: preserve source, history, assets, docs; audit baseline.
Acceptance: repo builds and tests pass on `main`.
Testing: `cargo build --workspace`, `cargo test --workspace`.

## Phase 1 — Core architecture

Goal: stable Rust foundation.
Dependency: Baseline.
Status: Complete.
Tasks: workspace, core crate, state machine, slots, command grammar, theme.
Acceptance: core compiles and tests pass.
Testing: core unit tests (110).

## Phase 2 — Application lifecycle

Goal: reliable module management (discover, load, unload, install, uninstall).
Dependency: 1.
Status: Tested.
Tasks: loader, quarantine, store install/uninstall, refresh.
Acceptance: module installs and uninstalls cleanly; slot updates without restart.
Testing: store tests + selftest.

## Phase 3 — IPC and security

Goal: secure communication and permissions.
Dependency: 1.
Status: Tested (capability model).
Tasks: IPC broker + ACL, Ed25519 verify, SHA-256, catalog validation.
Acceptance: unsigned/tampered modules rejected; ACL denies unauthorized routes.
Testing: core + store tests.
Note: Wasmtime sandbox is Phase 6; current model is in-process reference monitor.

## Phase 4 — Launcher UI

Goal: complete tri-panel interface.
Dependency: 1.
Status: Tested.
Tasks: Slint panels, drawers, overlays, gestures, responsive breakpoints.
Acceptance: panels open/close; overlays render; breakpoints verified.
Testing: ui tests, visual review on device.

## Phase 5 — Module SDK

Goal: standard application development interface.
Dependency: 2, 3.
Status: Tested (template builds + tests; manifest spec + host API docs).
Acceptance: a developer can build a module without reading launcher internals.
Testing: template builds and passes selftest.

## Phase 6 — Runtime (Wasmtime)

Goal: sandboxed module execution.
Dependency: 2, 3.
Status: Tested (host funcs, dispatch bridge, lifecycle entry, capabilities, memory limits, crash handling; 10 runtime + 3 shell tests pass; wasm32 target installed; Windows fuel-abort limitation remains).
Tasks: Wasmtime integration, module format, lifecycle APIs, host APIs, resource limits, crash/timeout handling.
Acceptance: module runs in sandbox with capability grants only.
Testing: runtime integration tests.

## Phase 7 — App Store

Goal: complete discovery and installation.
Dependency: 2, 3, 4.
Status: Tested on desktop (catalog, search, categories, install/uninstall/update, progress); device pending.
Tasks: catalog, search, categories, metadata, install/uninstall/update, verification, progress, errors.
Acceptance: end-to-end install → launch → update → uninstall on a device.
Testing: store tests + device smoke test.

## Phase 8 — Core applications

Goal: initial collection of ~15 applications.
Dependency: 5, 6, 7.
Status: Implemented (desktop; modules on `mod/<id>` branches).
Tasks: 14 module slots filled; app drawer builtin.
Acceptance: all slots install and launch from the store.
Testing: selftest + device launch.

## Phase 9 — Utilities and games

Goal: expand the ecosystem.
Dependency: 8.
Status: Not started.
Tasks: additional modules (games, media, dev tools).
Acceptance: new modules publish and install without shell changes.
Testing: module release workflow.

## Phase 10 — Themes and personalization

Goal: unified customizable experience.
Dependency: 4.
Status: Tested.
Tasks: theme engine, switcher, wallpaper-derived palette, WCAG AA enforcement.
Acceptance: themes apply at runtime; contrast tests pass.
Testing: `builtin_themes_meet_body_contrast`.

## Phase 11 — Platform integration

Goal: Android, Windows, Linux support.
Dependency: 1, 7.
Status: In development (Android; JNI bridge, wallpaper, capture, overlay, notifications; APK pipeline; native storage).
Tasks: JNI bridge, APK pipeline, native storage, notifications, permissions.
Acceptance: clean install and module flow on each platform.
Testing: device tests per platform.

## Phase 12 — Storage and AI

Goal: persistent data and assistant capabilities.
Dependency: 2, 7.
Status: Tested (backup/restore + assistant + data-persistence tested; local models deferred).
Tasks: module storage, data isolation, backup/restore (done), AI assistant (done), local models (not started).
Acceptance: data persists across reinstalls; assistant resolves commands.
Testing: storage + assistant tests.

## Phase 13 — Monitoring

Goal: diagnostics and resource management.
Dependency: 1.
Status: Tested (CPU ticks + RSS parsing, crash log hook added; long-running stability untested).
Tasks: CPU/mem monitoring (ticks + RSS), resource limits, crash reporting (panic hook), logging.
Acceptance: monitor reports real metrics; crashes do not kill the launcher.
Testing: long-running stability tests.

## Phase 14 — Performance

Goal: optimization and stability.
Dependency: 1.
Status: Tested (mandala-perf runs; RSS contributors documented; <5 MB deferred).
Tasks: cold boot, RSS, startup, module load performance.
Acceptance: documented numbers in `docs/performance.md`.
Testing: `tools/mandala-perf`.

## Phase 15 — Quality assurance

Goal: comprehensive testing.
Dependency: all.
Status: Tested (cargo test --workspace green: 16 suites; device runs pending).
Tasks: unit, integration, UI, module compat, device, security, installer, update, stability tests.
Acceptance: all suites green on CI.
Testing: `cargo test --workspace` + device runs.

## Phase 16 — CI/CD

Goal: automated building and publishing.
Dependency: 15.
Status: Tested (desktop CI + release + Android APK workflows present; YAML valid; tag-push artifact verification pending).
Acceptance: tag push produces signed artifacts.
Testing: workflow runs.

## Phase 17 — Release readiness

Goal: production validation and deployment.
Dependency: 16.
Status: In development (release checklist documented; device/cross-platform validation pending).
Tasks: clean installs, invalid signatures, corrupted packages, permission restrictions, crashes, offline, recovery, cross-platform.
Acceptance: all validation scenarios pass.
Testing: release checklist.
