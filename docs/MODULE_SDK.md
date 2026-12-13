# Mandala Module SDK — Manifest and Host API

Companion to `docs/module-store.md`. Defines the contract a module author needs.

## Module crate

A module is a Rust `cdylib` that depends on `mandala-module-api` and calls
`declare_module!`. The crate must export `mandala_module_entry`. The `id()`
returned by the module must match the file name the host loads (`<id>.so`)
and the catalog `id`.

## Manifest

Each module publishes a site-side manifest on the `website` branch at
`store/manifests/<id>.json`:

```json
{
  "id": "app-example",
  "label": "Example",
  "description": "One-line description shown in the Store."
}
```

`id` must match the module's `id()` and the catalog entry. `label` and
`description` are display text only.

## Host API

The host hands a `HostApi` to `init`. The module uses `Host::send` to talk to
other modules or the host through the ACL broker. Return codes:
`SEND_OK` (0), `SEND_ACL_DENIED` (1), `SEND_QUEUE_FULL` (2), `SEND_BAD_ARGS` (3).

Modules receive a private `data_dir` in `init`; all persistent state lives there.

## Actions

`launch` is sent when the user opens the module's slot. Other actions are
command-bar verbs. Replies are JSON `{"ok": bool, "text": string}`.

## ABI version

`ABI_VERSION` in `mandala-module-api`. Bump on any breaking change to
`ModuleVTable` or `HostApi`. The host rejects modules with a mismatched
`abi_version`.

## Signing and publishing

See `docs/module-store.md`: build, sign with `mandala-sign`, push a tag
`<id>/v<semver>` from the `mod/<id>` branch. The workflow publishes to the
`store` branch.

## Wasm runtime (Phase 6, in development)

The `mandala-runtime` crate (Wasmtime) runs modules in a sandbox with fuel and
memory limits and capability-gated host functions.

Entry points (tried in order): `_start`, then `main`. A module must export at
least one. Host imports live under the `host` module:

- `host.log(value: i32) -> ()`
- `host.allowed(target: i32) -> i32` (1 = granted, 0 = denied)
- `host.send(target: i32, action: i32) -> i32` (0 = SEND_OK, 1 = SEND_ACL_DENIED)

Capability grants and IPC dispatch are wired by the host via `HostState`.
Memory and fuel limits are enforced by the store.

Native cdylib modules (the current `mod/<id>` model) remain the shipping
format; Wasm migration is in progress.

Platform limitation: on Windows, wasmtime fuel exhaustion can abort the
process rather than trap cleanly. The runtime records a `timed_out` flag when
a trap message contains "fuel", but robust isolation may require running the
module in a separate process. Documented deviation; not yet implemented.
