# Mandala — Project Vision

## What Mandala is

Mandala is a cross-platform, modular application launcher and operating environment.
It is not just another Android launcher. It is an ecosystem where users install,
launch, manage and interact with independent applications (modules) through one
unified environment.

One Mandala platform. Multiple independent applications. One unified experience.

## Why we build it

Applications should be independent, installable, and removable without breaking
the host environment. One shell should host many applications with one consistent
interface across platforms. Status is derived from real evidence, not claimed.

## What we are building

Mandala combines five things:

1. An operating-system-style desktop environment (the launcher).
2. An application launcher (tri-panel spatial canvas).
3. An application store (discovery, install, update, uninstall).
4. A modular application runtime (signed native modules loaded at runtime).
5. A secure application-management system (Ed25519 + SHA-256 + ACL).

Plus personalization, themes, and AI-assisted capabilities.

## What Mandala looks like

- A central workspace with a command input.
- Drawers holding installed applications.
- A launcher to open applications.
- A store to discover and install new applications.
- Independent applications running inside the environment.
- System settings and personalization.
- A consistent interface across applications.

Applications are not built into the launcher. They are installable and removable
independently. Uninstalling one application does not break the launcher or the
others.

## What makes Mandala different

The modular architecture. Each application is an independent module with its own
release cycle. The launcher ships as a shell; modules are signed shared
libraries published separately and installed at runtime.

## Long-term vision

A universal application platform, not an Android-only launcher. The same
ecosystem should eventually support Android, Windows, Linux, and other
platforms where the runtime and platform integration can run. A unified
application ecosystem, not a replacement for the underlying operating system.

## Five products

1. Mandala Launcher — the unified interface and workspace.
2. Mandala Runtime — the engine that executes independent applications.
3. Mandala Store — distribution and management platform.
4. Mandala SDK — tools developers use to create applications.
5. Mandala Ecosystem — first-party and third-party applications.

All five must work together.

## Architecture principles

- Rust core + Slint UI + signed module store.
- Capability-based access: modules run in the host process, but IPC is mediated
  by an ACL broker; only Ed25519-signed modules load. This is a reference
  monitor, not OS-level memory or syscall isolation. See `README_right_now.md`.
- One ABI, one loader, one signature pipeline across platforms.
- Modules are released independently from their own branches (`mod/<id>`).
- Status is derived, not bookkept: store rows hash the installed file and
  compare to the catalog.

## Completion criteria

Written code does not mean implemented functionality. Every feature needs a
working test. Status levels:

- Not started — no implementation.
- In development — code being written.
- Implemented — code exists.
- Integrated — connected to other components.
- Tested — tests pass.
- Verified — real-world workflow works.
- Complete — acceptance criteria satisfied.

## Baseline

Repository: `sairajKhilariArch/mandala-launcher`. Technical detail lives in
`docs/` (see `docs/comprehensive_project_architecture_roadmap.md`,
`docs/comprehensive_minimalist_launcher_architecture.md`, `docs/design-system.md`,
`docs/module-store.md`, `docs/MODULE_SDK.md`, `docs/performance.md`,
`docs/release-checklist.md`) and is not duplicated here. This file holds the
vision; `IMPLEMENTATION_STATUS.md` holds current state; `MASTER_ROADMAP.md`
holds the phased plan.
