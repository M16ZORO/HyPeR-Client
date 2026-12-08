# HyPeR Client in-game Fabric mod

This is the separate Minecraft-side component. It owns the in-game Right Shift menu and HUD editor; the launcher window cannot draw overlays inside the Minecraft process.

Target baseline: Fabric API / Minecraft Java 1.21.4. Compatibility with other game versions will be handled through version-specific builds.

## Build

The Windows CI pipeline builds this project separately and publishes the mod JAR as a workflow artifact. Do not install a JAR into a user's mods folder until its target Minecraft and Fabric API versions match their profile.

## Planned menu

- Right Shift opens the HyPeR menu.
- Searchable categories and per-module toggles.
- HUD editor with draggable widgets and saved positions.
- Settings are stored per Minecraft instance.
- Original HyPeR branding and implementation; no copied Lunar Client assets or proprietary code.
