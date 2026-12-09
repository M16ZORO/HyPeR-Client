# HyPeR Client in-game Fabric mod

This is the Minecraft-side component of the integrated HyPeR Client experience. It owns the in-game menu, module registry, HUD rendering, and HUD editor.

## Current target

- Minecraft Java Edition 1.21.4
- Fabric Loader / Fabric API
- Java 21

This is the only currently configured and CI-built in-game target. Other Minecraft versions require separate adapters and builds; do not install this JAR on another game version.

## Implemented in this target

- Right Shift opens and closes the HyPeR menu.
- Module registry with stable module metadata, categories, descriptions, and default states.
- Search field filters modules by name, category, or description.
- Category filters for All, HUD, PvP, and Utility.
- Clickable module rows with enabled/disabled state.
- HUD widgets for FPS, coordinates, keystrokes, and server ping (when connected to a multiplayer server).\n- Optional Auto Sprint module that follows vanilla hunger and sneak restrictions.
- Drag-and-drop HUD positioning.
- Module states and HUD positions saved to hyperclient.json using a temporary file and atomic replacement where supported.
- Malformed or missing settings fall back to safe defaults.

The PvP category currently contains Auto Sprint; this is a basic movement convenience feature, not a combat automation module. The registry is designed to add modules without hard-coding menu layout for each one; a module is not considered implemented until it has real behavior and tests.

## Build

The Windows CI pipeline builds this project separately and publishes the mod JAR as a workflow artifact. Do not install a JAR into a user's mods folder unless its target Minecraft and Fabric API versions match their profile.

## Architecture notes

Minecraft mods run inside the Java Virtual Machine. The native Rust/Tauri launcher can own installation, profiles, and process orchestration, but the in-game Minecraft integration requires a JVM-compatible entrypoint and version/loader-specific adapters.

## Development attribution

This project-specific code and documentation were developed with assistance from **ChatGPT by OpenAI** as the primary AI coding assistant. Third-party tools and libraries remain the work of their respective maintainers; see the repository's [CREDITS.md](../CREDITS.md) and [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

Want to help? Contact the project maintainer on Discord: **hyper.cs**. See [CONTRIBUTING.md](../CONTRIBUTING.md).
