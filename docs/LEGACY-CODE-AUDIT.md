# Legacy Project Reuse Audit

## Purpose

This document records how the archived HyPeR prototypes and the supplied Prism Launcher source archive are evaluated for the current HyPeR Client rebuild.

The goal is to reuse useful work without importing incompatible architecture, unverified behavior, or licensing obligations that conflict with the project's selected Apache-2.0 license.

## Sources inspected

- `HyPeR-Client-starter.zip`: an early Tauri 2 + React + TypeScript UI and architecture starter. Its README explicitly describes it as a foundation/prototype and lists authentication, game metadata, downloads, installation, modpack integration, and process management as unfinished.
- `HyPeR-UI-Concept.zip`: a browser-only visual/interaction prototype. Its launch button is a preview; its module cards are demo data; its in-game menu is not a Minecraft mod.
- `PrismLauncher-develop.zip`: a separate C++/Qt Minecraft launcher source tree. Its included LICENSE and COPYING.md identify Prism Launcher as GNU GPL version 3.

## Reuse decisions

### HyPeR-owned prototype material

The early HyPeR starter and UI concept are project-specific prototypes. Their useful design decisions and feature concepts can be carried forward into the current HyPeR implementation. The current repository already contains a later Tauri/Rust launcher, React interface, and a Fabric client mod; those current implementations remain the source of truth.

Prototype-only behavior must not be represented as a working feature. In particular, sample mod toggles, mock player data, browser-only HUD previews, and preview launch buttons are not evidence of a functioning game integration.

### Prism Launcher

Prism Launcher is valuable as a behavioral and architectural reference for Minecraft version handling, Java management, instance organization, mod-platform workflows, and launch preparation.

However, the supplied Prism source is GPL-3.0 and is a C++/Qt codebase, while HyPeR has selected Apache-2.0 and uses Rust/Tauri with a React frontend. Therefore:

- Do not copy, port, translate, or adapt Prism GPL-covered implementation code into the Apache-2.0 HyPeR codebase without a deliberate project-wide licensing change or separate permission from the relevant copyright holders.
- Use the archive for high-level behavioral study and independent implementation only.
- Reimplement required behavior in HyPeR's own architecture, based on public Minecraft/Mojang specifications and independently authored code.
- Revisit this decision before distribution if the project owner chooses to change the licensing strategy.

The archive contains third-party dependencies and notices as well; its license must not be assumed to cover every bundled component identically.

## Current implementation remains authoritative

The current repository's Rust/Tauri backend, React launcher, and Minecraft-side Fabric adapter are the maintained implementation. The archived starter is not a replacement for the current engine, and the Prism C++/Qt application is not a drop-in backend for Tauri.

## Release safeguards

- Preserve the project's Apache-2.0 licensing decision unless the maintainer explicitly changes it after reviewing the consequences.
- Keep third-party notices accurate and add notices for any newly introduced dependency.
- Do not claim a prototype feature is complete until it is connected to real backend/game behavior and covered by tests.
- Validate Windows packaging and actual Minecraft launch behavior before calling a release ready.
