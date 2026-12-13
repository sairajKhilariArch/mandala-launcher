# Release readiness checklist (Phase 17)

Validation scenarios for a Mandala release. Each item is either verified
locally or pending a real device / platform.

## Verified locally

- [x] `cargo build --workspace` succeeds (all crates + tools).
- [x] `cargo test --workspace` passes (16 suites, 0 failures).
- [x] `cargo clippy --workspace --all-targets` has no errors.
- [x] `mandala-shell --selftest` passes (0 modules, 14 slots).
- [x] Offline catalog fetch falls back to the cached catalog (store test).
- [x] Panic hook writes to `<home>/crash.log` (`install_crash_handler`).
- [x] Invalid module signatures rejected by the store (store tests).
- [x] Corrupted packages: store fetch fails verification (store tests).
- [x] Workflow YAML valid (PyYAML).

## Pending (requires device / platform)

- [ ] Clean install on a fresh machine (Linux, macOS, Windows).
- [ ] Clean install on Android device (APK install + first run).
- [ ] Permission restrictions (POST_NOTIFICATIONS, storage).
- [ ] Crash recovery on real hardware (process restart, data intact).
- [ ] Cross-platform smoke test (Linux X11/Wayland, macOS, Windows).
- [ ] Tag push produces signed artifacts (release workflow run).
EOF