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
