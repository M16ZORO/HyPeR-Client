# HyPeR Client

A Windows-first Minecraft: Java Edition launcher and client with an original dark purple/black interface.

## Project goals

- Windows 10 and Windows 11 support.
- Official Microsoft account sign-in; credentials are entered only on Microsoft's sign-in pages.
- Minecraft Java version discovery and installation using official version metadata.
- Isolated game instances and profiles.
- Fabric loader support, with other loaders evaluated incrementally.
- Modrinth-powered mod discovery and dependency-aware installation.
- Modpacks, server shortcuts, and profile management.
- Skin preview and a polished launcher dashboard.
- A separate Fabric client-side mod for the in-game HUD/mod menu (Right Shift), draggable HUD widgets, and per-feature settings.
- A reproducible Windows installer and automated build checks.

## Security and compatibility

HyPeR Client will not collect Microsoft passwords, bypass Microsoft authentication, or bundle pirated game files. Users must own Minecraft: Java Edition and sign in through the official Microsoft flow.

The launcher will use official Minecraft metadata and verify downloaded files where checksums are provided. Existing game data must not be deleted during updates or migrations without explicit user confirmation.

## Development status

This repository was just initialized. No production launcher or installer is available yet. Features will be implemented and tested in stages; a successful CI build is not by itself proof that Minecraft launches correctly.

## Planned components

- `launcher/` — desktop launcher application and UI.
- `game-agent/` — Minecraft version resolution, runtime provisioning, and process launch.
- `client-mod/` — Fabric in-game HUD and mod menu.
- `packaging/` — Windows installer configuration.
- `.github/workflows/` — Windows build and validation workflows.

## Licensing

Before incorporating third-party launcher code, each dependency and source component will be reviewed for license compatibility. Any GPL-derived component will retain its required notices and corresponding source obligations.

## Contributions

This is a private project. See the repository issues and project documentation for implementation decisions.
