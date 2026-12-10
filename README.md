<p align="center"><img src="https://raw.githubusercontent.com/M16ZORO/HyPeR-Client/main/assets/hyper-client-logo.jpg" alt="HyPeR Client logo" width="320"></p>

# HyPeR Client

[![Beta](https://img.shields.io/badge/status-BETA-orange)](#beta-status) [![Development progress](https://img.shields.io/badge/development%20progress-0%25-blue)](#development-progress)

**ONE LAUNCHER. EVERY PLAYSTYLE.** HyPeR Client is a Windows-first, all-in-one Minecraft: Java Edition client project with a black and neon-purple pixelated identity. The goal is to combine the launcher, in-game client menu, HUD, mod management, performance tools, profiles, and multiplayer conveniences into one integrated experience.

## Beta status

**Everything in this repository is currently BETA / pre-release.** This includes the launcher application, user interface, Windows installer, Fabric client mod, scripts, features, and documentation. Components may be incomplete, unstable, change without notice, or contain bugs. Builds and successful CI checks do not mean the product is finished or fully tested. Use beta builds for testing only, keep backups of important Minecraft worlds and files, and report issues before relying on the software.

HyPeR Client is not a finished or stable release. Features described as implemented are still beta and may not work correctly in every environment.

## All-in-one product vision

HyPeR is being developed as one connected client experience inspired by the convenience and feature breadth of clients such as Dawn, FastClient, and Lunar Client. HyPeR will have its own implementation, visual identity, and code. It will not copy proprietary source code, branding, artwork, or assets, and it is not affiliated with those projects.

The integrated experience is planned to include:

- **Launcher and account center:** official Microsoft authentication, multiple accounts, ownership checks, version selection, Java management, and game launching.
- **In-game client menu:** searchable modules, categories, toggles, settings, keybinds, favorites, and profiles.
- **Custom HUD:** movable and configurable keystrokes, CPS, FPS, ping, coordinates, armor, potion effects, and other supported widgets.
- **PvP toolkit:** configurable client-side displays and quality-of-life modules.
- **Survival and SMP toolkit:** waypoints, server shortcuts, status widgets, and useful world information.
- **Performance toolkit:** carefully selected compatible optimizations, lightweight defaults, and measurable performance checks.
- **Mod and modpack manager:** automatic and manual installation, dependency/conflict checks, updates, and profile-aware selections.
- **Profiles and servers:** shared game files, separate settings, playstyle profiles, and a built-in server manager.
- **Updates and languages:** user-confirmed updates and a multilingual interface.

These are product goals, not a claim that every feature is already implemented. See [the all-in-one architecture and implementation plan](docs/ALL-IN-ONE-ARCHITECTURE.md) for the technical design and honest status.

## Legacy and modern Minecraft support

The compatibility target is **Minecraft Java Edition 1.8.9 through the latest stable release, including the versions in between**. Modern Minecraft is a first-class target, not a secondary or maintenance-only branch.

Different Minecraft generations require different loader and API integrations. HyPeR will use dedicated version/loader adapters: a suitable legacy adapter for 1.8.9, maintainable adapters for intermediate versions, and actively updated modern Fabric adapters. Additional loader support will be added where it can be maintained and tested reliably.

**Important:** this is the compatibility target, not current verified support. The current mod implementation targets Fabric on Minecraft 1.21.4 only. The current CI workflow builds that one mod target; a verified 1.8.9 adapter and broad version matrix have not yet been delivered. A version will be advertised as supported only after its build, installation, automated checks, and in-game validation pass.

## Product decisions

- Official Microsoft authentication with support for multiple accounts.
- All Minecraft Java playstyles: PvP, Survival, SMP, creative, modded, and custom play.
- Both automatic and manual mod management.
- Shared Minecraft game files with separate per-profile settings.
- Automatic Java detection and runtime management.
- Updates downloaded automatically but installed only after user confirmation.
- No telemetry or tracking.
- Multiple interface languages.
- Built-in server management.
- Website and GitHub Releases distribution.

These are accepted product requirements, not proof that every feature is complete.

## Complete rebuild

HyPeR Client is undergoing a **complete rebuild from the ground up** because development exposed numerous problems that made it harder to maintain and move forward reliably. These include incomplete integration between the launcher and in-game client, unfinished end-to-end game setup and launch flows, gaps in Minecraft-version compatibility, and defects discovered during automated validation. Continuing to layer features onto an inconsistent foundation would increase the risk of more failures, so the project is being comprehensively reviewed, reorganized, corrected, and rebuilt.

The rebuild progress baseline is **0%**. This resets the rebuild tracker only; it does not erase Git history or discard useful existing work. Existing code and documentation will be audited, retained where sound, refactored where necessary, and replaced where the design is unreliable.

The goal is a **complete, stable, and error-free HyPeR Client**, with zero known defects at release. Every component must be reviewed, tested, and verified before it is marked complete. We will not call the project error-free merely because it compiles or a CI run turns green; the relevant automated checks, clean-install and upgrade checks, compatibility checks, security and data-preservation checks, and real gameplay validation must pass first. No software project can honestly guarantee that no undiscovered bug exists, but the release standard is to find and fix every defect the verification process can identify.

### Rebuild progress

**Rebuild progress: 0%** — the new baseline for the complete rebuild after the problems encountered during development; previous work remains in Git history and will be audited. Progress will increase only as rebuilt components pass their defined verification gates.

An early-access Windows NSIS installer has been produced by CI. This is a **beta development build**, not a finished public release. A successful CI run proves only the checks and packaging steps that actually ran; the installer still needs an installation and gameplay test on a Windows PC.

### Existing foundation under audit

The following items are present in the repository and will be audited as part of the rebuild; their presence alone does not mean they have passed the new quality gates.

- Tauri 2 desktop shell with a React, TypeScript, and Vite interface.
- Official Mojang Minecraft version-manifest retrieval and a version-metadata resolver that accepts only exact versions from the official manifest, validates Mojang metadata/download origins, checks the client SHA-1 format and size, and validates the asset-index metadata.
- A first vanilla provisioning step that downloads the official client JAR, enforces Mojang's declared size, verifies its SHA-1 and ZIP signature, and stages the JAR plus version JSON before finalizing the version directory. A platform-aware library resolver evaluates Mojang OS/architecture/version/feature rules, selects native classifiers, validates Maven paths and trusted HTTPS origins, and exposes the resolved artifact list in the launcher. A library download action now downloads artifacts sequentially, enforces per-file and aggregate size limits, verifies published SHA-1 hashes and declared sizes, rejects unsafe redirects and symlinked destination components, stages files before finalizing them, and preserves existing files. Older metadata that does not publish hashes is explicitly reported as unverified; existing legacy files are retained without being falsely marked checksum-verified. The launcher now also downloads and verifies the official asset index and each asset object, checking Mojang SHA-1 hashes and sizes, validating trusted origins and redirects, limiting individual and aggregate sizes, and preserving existing files that fail verification. Windows native archive extraction is now implemented with archive checksum revalidation, ZIP-entry traversal and symlink rejection, per-entry and aggregate extraction limits, staging, and preservation of existing native directories. Windows Mojang Java runtime provisioning is now implemented with official manifests and verified files; authenticated launching is still outstanding.
- Modrinth mod search and single-JAR installation with explicit Minecraft-version/loader compatibility revalidation, trusted HTTPS download-origin checks (including the final response URL), bounded downloads, SHA-512 checksum validation, ZIP/JAR signature validation, symlink-safe mods-directory checks, and create-new temporary-file installation. Required dependency resolution and profile-specific loader integration are not yet complete.
- Java runtime detection and default Minecraft game-directory discovery.
- Fabric installer download and invocation for the selected Minecraft version.
- Separate Fabric client mod for Minecraft 1.21.4 with a registry-backed module center, live search, category filters, clickable module toggles, FPS/coordinates/keystrokes/ping HUD, Auto Sprint, draggable HUD positions, and persistent settings with migration from the original HUD config format.
- Windows NSIS installer packaging and third-party attribution notices.

### Rebuild work remaining

- Microsoft OAuth and Minecraft Services authentication.
- Windows vanilla version preparation is implemented in the backend: official client JAR and version JSON verification; platform-aware library resolution and downloads; asset-index, asset-object, and logging-config downloads; guarded native archive extraction; and official Mojang Java runtime selection/installation. Downloads use trusted-origin checks, declared-size and SHA-1 validation where published, bounded sizes, symlink-safe paths, staged writes, and repeatable verification. A one-click preparation command sequences these steps. The newest implementation is still awaiting its own complete Windows CI result, so this is implementation status, not a release-readiness claim.
- A launch-plan builder now verifies the installed client, libraries, assets, natives, and Java runtime, then builds the classpath and version-specific JVM/game arguments (including legacy `minecraftArguments` parsing). Actual process launch, official Microsoft authentication, secure token storage, and crash/exit supervision remain outstanding.
- Shared Minecraft game files with separate per-profile settings. Version and memory preferences are saved in the UI; per-profile mod selections are stored separately by the backend, but the not-yet-implemented launch engine does not apply them to a game process yet.
- Expanded in-game module framework, typed module settings, keybind customization, full HUD editor controls, and the planned PvP/Survival/SMP feature set. The searchable categorized menu and initial registry foundation are implemented, and five modules currently have defined behavior: Keystrokes, FPS Counter, Coordinates, Auto Sprint, and Ping. A local persistent server manager now supports validated add/list/remove operations.
- Verified compatibility adapters and CI coverage for 1.8.9, intermediate versions, and the latest stable release.
- Dependency-aware Modrinth installation and modpack import/export.
- Direct server joining, skin preview, and broader in-game module settings.
- End-to-end install, launch, gameplay, update, and uninstall testing on Windows 10 and 11.

## Build and validation

The CI pipelines build the frontend, run Rust unit tests, build the current Fabric client mod, and package the Windows NSIS installer. A green pipeline is not a substitute for testing the installer and launching Minecraft on a real Windows machine. **All CI artifacts are beta builds until a stable release is explicitly announced.**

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
