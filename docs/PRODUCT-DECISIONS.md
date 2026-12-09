# HyPeR Client — Maintainer Product Decisions

This document records the maintainer's accepted product requirements. A decision is not evidence that the corresponding feature has shipped; implementation status is stated separately.

## Accepted decisions

| Area | Decision |
|---|---|
| Product format | One integrated, all-in-one Minecraft Java client experience: launcher + in-game client + mod/HUD/performance tools |
| Product inspiration | Feature breadth and convenience comparable to Dawn Client, FastClient, and Lunar Client, implemented independently |
| Minecraft compatibility target | Minecraft Java 1.8.9 through the latest stable release, including intermediate versions |
| Version strategy | Dedicated version/loader adapters; modern releases are a first-class development target alongside legacy versions |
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

## All-in-one product requirements

The desktop launcher and in-game client are parts of one product and must be integrated rather than treated as unrelated applications.

The launcher is responsible for accounts, game/runtime provisioning, version and loader selection, mod/modpack management, profiles, servers, updates, and launching Minecraft. The in-game component is responsible for the HyPeR module menu, HUD, keybinds, PvP utilities, Survival/SMP utilities, and client-side performance controls.

The feature goal is a coherent, convenient experience comparable in breadth to established all-in-one clients. HyPeR must use original code and branding. Do not copy proprietary source, assets, artwork, or trademarks, and do not imply affiliation with Dawn, FastClient, or Lunar Client.

## Compatibility policy

The goal is 1.8.9 through the latest stable Minecraft Java release, including intermediate versions. Legacy and modern support are equally important product goals. Use version/loader-specific adapters because Minecraft APIs and mod-loader support differ between releases. Do not claim a version is supported until its adapter builds, installs, passes automated checks, and receives in-game smoke testing.

## Complete rebuild and quality standard

The project is undergoing a complete rebuild from the ground up because development exposed numerous problems: incomplete launcher-to-game integration, unfinished authentication and launch flows, compatibility gaps across Minecraft generations, and defects revealed by automated validation. Extending an inconsistent foundation without addressing these issues would create unnecessary maintenance and reliability risks. Existing source code is an auditable starting point, not an untouchable baseline: preserve sound implementations, refactor fragile areas, and replace components whose design creates avoidable compatibility or maintenance problems. The rebuild progress baseline is 0%; this resets the rebuild tracker, not Git history.

The goal is a complete, stable, and error-free product, with zero known defects at release. Do not claim that the software is error-free merely because it compiles or CI is green. Each component must pass code review, relevant unit/integration tests, security and data-preservation checks, compatibility checks, and in-game validation before it is marked complete. No process can honestly prove that every possible undiscovered bug is absent, so the release standard is to identify and fix every defect the required verification can detect.

## Implementation status

The repository is an early beta. The decisions above are the target behavior, not a claim that the features are complete.

- **All-in-one integration:** not complete. The repository has a Tauri/React launcher foundation and a separate small Fabric mod; the full launcher-to-game feature pipeline is still outstanding.
- **Current mod baseline:** one Fabric implementation for Minecraft 1.21.4 with a basic Right Shift menu and three HUD modules (keystrokes, FPS, coordinates).
- **Compatibility:** current CI builds only the 1.21.4 Fabric target. No verified 1.8.9 adapter or complete intermediate-version matrix is currently delivered.
- **Apache 2.0:** license text is included at the repository root.
- **Microsoft accounts:** official authentication is not yet implemented; a maintainer-owned public client ID and Minecraft Services approval are still required. Never add a client secret to the desktop application.
- **Playstyles:** product direction and profile concepts exist; all playstyle workflows are not complete.
- **Mods:** Modrinth search/download and basic installed-JAR controls exist; dependency resolution, full automatic profile-aware activation, and modpack workflows remain incomplete.
- **Updates:** a user-confirmed updater is not yet implemented.
- **Privacy:** no telemetry or tracking is an explicit product requirement; keep new code free of analytics, usage reporting, and tracking SDKs.
- **Website and GitHub Releases:** GitHub CI packaging exists; a public website and polished release/update flow remain to be built.
- **Branding:** the current interface uses a dark purple/black direction; final pixelated lightning branding and production assets remain to be integrated.
- **Java:** Java detection exists; automatic compatible runtime provisioning/management is not complete.
- **Profiles:** the backend now resolves profiles to the shared standard Minecraft game directory. Installed mod JARs are shared, while each profile's enabled/disabled selection is stored separately under the HyPeR Client application-data directory; changing a selection does not rename, move, or delete a shared JAR. The launcher does not yet have a Minecraft launch engine, so saved mod selections are not yet applied to a running game. Version and memory preferences also still need to be connected to launch configuration.
- **Servers:** local persistent server add/list/remove is implemented with input validation; direct server joining and status/ping checks remain unimplemented.
- **Languages:** localization infrastructure and translations are not yet implemented.

## Non-negotiable safety and compatibility requirements

- Use Microsoft's official authentication and entitlement checks only.
- Never store Microsoft passwords, client secrets, or raw access tokens in frontend local storage or logs.
- Do not delete existing Minecraft data during migration or updates without explicit user consent.
- Verify downloaded game and mod files using trusted metadata and checksums where available.
- Do not add telemetry, analytics, crash uploads, or tracking without changing this decision with explicit maintainer approval.
- Ask for confirmation before applying launcher self-updates.
