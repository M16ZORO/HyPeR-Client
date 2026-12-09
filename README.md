# HyPeR Client

[![Beta](https://img.shields.io/badge/status-BETA-orange)](#beta-status) [![Development progress](https://img.shields.io/badge/development%20progress-65%25-blue)](#development-progress)

A Windows-first, multilingual, general-purpose Minecraft: Java Edition launcher with a black and neon-purple pixelated identity, supporting every playstyle. HyPeR Client is designed for competitive players without leaving out Survival, SMP, and other playstyles.

## Beta status

**Everything in this repository is currently BETA / pre-release.** This includes the launcher application, user interface, Windows installer, Fabric client mod, scripts, features, and documentation. Components may be incomplete, unstable, change without notice, or contain bugs. Builds and successful CI checks do not mean the product is finished or fully tested. Use beta builds for testing only, keep backups of important Minecraft worlds and files, and report issues before relying on the software.

HyPeR Client is not a finished or stable release. Features described as implemented are still beta and may not work correctly in every environment.

## Product direction

HyPeR Client targets the wider Minecraft Java community: PvP, Survival, SMP, creative building, modded play, and custom playstyles. The maintainer's selected product requirements are:

- Official Microsoft authentication with support for multiple accounts.
- Both automatic and manual mod management.
- Shared Minecraft game files with separate per-profile settings.
- Automatic Java detection and runtime management.
- Updates downloaded automatically but installed only after user confirmation.
- No telemetry or tracking.
- Multiple interface languages.
- Built-in server management.
- Website and GitHub Releases distribution.

These are product requirements, not a claim that every item is already implemented. The planned experience includes distinct playstyle profiles for:

- **PvP:** a focused setup for competitive play, configurable HUD elements, and performance-oriented options.
- **Survival and SMP:** a convenient setup for long-running worlds, communities, and multiplayer servers.
- **Custom play:** profiles that can eventually combine different Minecraft versions, loaders, mods, and settings.

These are product goals, not a claim that every profile feature is already implemented. See the status and remaining work below for what is currently available.

## Current development status

### Development progress

**Estimated overall development progress: 65% complete toward the planned full build (approximately 35% remaining).** This is a maintainer-facing development estimate, not a measured test-coverage score or a claim that the launcher is release-ready. The remaining work includes official Microsoft/Minecraft authentication, complete game installation and launching, applying profile-specific mod selections at launch, remaining launcher features, and end-to-end Windows testing. This percentage will be revised as those features are implemented and verified.

An early-access Windows NSIS installer has been produced by CI. This is a **beta development build**, not a finished public release. A successful CI run proves only the checks and packaging steps that actually ran; the installer still needs an installation and gameplay test on a Windows PC.

### Implemented foundation

- Tauri 2 desktop shell with a React, TypeScript, and Vite interface.
- Official Mojang Minecraft version-manifest retrieval.
- Modrinth mod search and single-JAR installation with compatibility filtering, filename validation, download-size limits, and SHA-512 verification.
- Java runtime detection and default Minecraft game-directory discovery.
- Fabric installer download and invocation for the selected Minecraft version.
- Separate Fabric client mod with Right Shift menu, FPS/coordinates/keystrokes HUD, draggable HUD positions, and persisted module/HUD settings.
- Windows NSIS installer packaging and third-party attribution notices.

### Not yet complete

- Microsoft OAuth and Minecraft Services authentication.
- Full Minecraft version installation: client, libraries, assets, natives, and compatible Java runtime provisioning.
- Launching Minecraft with authenticated game arguments and monitoring its process.
- Shared Minecraft game files with separate per-profile settings. Version and memory preferences are saved in the UI; per-profile mod selections are stored separately by the backend, but the not-yet-implemented launch engine does not apply them to a game process yet.
- Dependency-aware Modrinth installation and modpack import/export.
- Persistent server management, skin preview, and broader in-game module settings.
- End-to-end install, launch, gameplay, update, and uninstall testing on Windows 10 and 11.

## Build and validation

The CI pipelines build the frontend, run Rust unit tests, build the Fabric client mod, and package the Windows NSIS installer. A green pipeline is not a substitute for testing the installer and launching Minecraft on a real Windows machine. **All CI artifacts are beta builds until a stable release is explicitly announced.**

## Security and compatibility

HyPeR Client will not collect Microsoft passwords, bypass Microsoft authentication, reuse another launcher's client ID, or bundle pirated game files. Users must own Minecraft: Java Edition and sign in through Microsoft's official authentication flow. Before public sign-in can be enabled, the maintainer must configure HyPeR Client's own Microsoft public-client ID and obtain Minecraft Services approval for that ID; see [Microsoft authentication setup](docs/MICROSOFT-AUTH.md).

The launcher will use official Minecraft metadata and verify downloaded files where checksums are provided. Existing game data must not be deleted during updates or migrations without explicit user confirmation.

## Development, credits, and AI disclosure

The project-specific application code, scripts, build configuration, CI workflow configuration, and project documentation in this repository have been developed with assistance from **ChatGPT by OpenAI**, which has been used as the primary AI coding assistant throughout this development work. The repository's commit history records the changes.

This disclosure does not mean that ChatGPT, OpenAI, or the developers of any dependency own or created the third-party tools listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Tauri, React, TypeScript, Vite, Rust, Fabric, Modrinth, and other upstream projects remain the work of their respective maintainers and contributors and are subject to their own licenses and terms. Human project ownership, review, testing, and release decisions remain the responsibility of the project maintainer.

See [CREDITS.md](CREDITS.md) for the fuller development attribution and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for dependency and trademark notices.

## Contributions

Community help is welcome, including code contributions, testing, bug reports, documentation, UI/UX ideas, and compatibility feedback.

**Want to help?** Contact the maintainer:
- **Discord:** `hyper.cs`
- **Reddit:** [u/ITACHI_0112](https://www.reddit.com/user/ITACHI_0112/)

Contribution instructions and both contact details are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Licensing

The project source is licensed under the [Apache License, Version 2.0](LICENSE). Third-party dependencies, bundled mods, assets, and services remain subject to their own licenses and terms; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The Apache license does not grant permission to use project trademarks or branding.
