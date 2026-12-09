# HyPeR Client — Maintainer Product Decisions

This document records the maintainer's accepted product requirements. A decision is not evidence that the corresponding feature has shipped; implementation status is stated separately.

## Accepted decisions

| Area | Decision |
|---|---|
| Project license | Apache License 2.0 |
| Authentication | Official Microsoft authentication; support multiple Microsoft accounts |
| Playstyles | All Minecraft Java playstyles, including PvP, Survival, SMP, creative, and custom play |
| Mod management | Both automatic and manual management |
| Updates | Check and download updates automatically, but require user confirmation before applying |
| Privacy | No telemetry or tracking |
| Distribution | Project website and GitHub Releases |
| Branding | Black and neon purple, pixelated |
| Java | Automatically detect and manage compatible Java runtimes |
| Profiles | Share Minecraft game files while keeping profile settings separate |
| Servers | Built-in server manager |
| Languages | Multiple languages |

## Implementation status

The repository is an early beta. The decisions above are the target behavior, not a claim that the features are complete.

- **Apache 2.0:** license text is included at the repository root.
- **Microsoft accounts:** official authentication is not yet implemented; a maintainer-owned public client ID and Minecraft Services approval are still required. Never add a client secret to the desktop application.
- **Playstyles:** product direction and profile concepts exist; all playstyle workflows are not complete.
- **Mods:** Modrinth search/download and basic installed-JAR controls exist; dependency resolution, full automatic profile-aware activation, and modpack workflows remain incomplete.
- **Updates:** a user-confirmed updater is not yet implemented.
- **Privacy:** no telemetry or tracking is an explicit product requirement; keep new code free of analytics, usage reporting, and tracking SDKs.
- **Website and GitHub Releases:** GitHub CI packaging exists; a public website and polished release/update flow remain to be built.
- **Branding:** the current interface uses a dark purple/black direction; final pixelated lightning branding and production assets remain to be integrated.
- **Java:** Java detection exists; automatic compatible runtime provisioning/management is not complete.
- **Profiles:** the chosen architecture is one shared Minecraft game directory with separate profile settings. The current per-profile game-directory code is transitional and must be migrated before claiming this decision is implemented. Mod enablement must be profile-specific in settings and must not rename or move shared JAR files in a way that changes every profile.
- **Servers:** persistent server management is not yet implemented.
- **Languages:** localization infrastructure and translations are not yet implemented.

## Non-negotiable safety and compatibility requirements

- Use Microsoft's official authentication and entitlement checks only.
- Never store Microsoft passwords, client secrets, or raw access tokens in frontend local storage or logs.
- Do not delete existing Minecraft data during migration or updates without explicit user consent.
- Verify downloaded game and mod files using trusted metadata and checksums where available.
- Do not add telemetry, analytics, crash uploads, or tracking without changing this decision with explicit maintainer approval.
- Ask for confirmation before applying launcher self-updates.
