# HyPeR Client — All-in-One Product Architecture

## Product definition

HyPeR Client is intended to be a complete, integrated Minecraft: Java Edition client experience, not merely a launcher that downloads a small collection of mods. The launcher, game setup, mod management, in-game client menu, HUD, performance tools, profiles, and server shortcuts should work together as one product.

The product takes inspiration from the convenience and breadth users associate with Dawn Client, FastClient, and Lunar Client. HyPeR must remain an independent implementation: do not copy their proprietary source code, artwork, branding, UI assets, or protected content, and do not imply endorsement or affiliation.

## One product, two connected layers

### Desktop launcher

The Windows desktop application is the control center. It is responsible for:

- Official Microsoft sign-in, account switching, and Minecraft ownership checks.
- Discovering Minecraft versions and compatible mod loaders.
- Installing and updating game versions, Java runtimes, loaders, libraries, assets, and client components.
- Installing, updating, enabling, disabling, and removing compatible mods with dependency/conflict checks.
- Managing modpacks, game profiles, memory settings, Java settings, and shared game files.
- Managing multiplayer server entries and launching a selected server.
- Checking for HyPeR updates and asking before applying them.
- Preserving existing Minecraft data and never silently deleting worlds, screenshots, resource packs, or settings.

### In-game HyPeR client

The JVM-side client component provides the experience while Minecraft is running:

- A consistent HyPeR menu and module framework.
- Searchable categories, module toggles, settings, keybinds, favorites, and profiles.
- A configurable HUD with movable, scalable, and hideable widgets.
- PvP tools such as keystrokes, CPS, FPS, ping, coordinates, armor, potion status, combo information, and other legitimate client-side displays.
- Survival/SMP utilities such as waypoints, coordinates, status displays, and configurable quality-of-life widgets.
- Performance options and carefully selected compatible optimization integrations.
- Per-profile configuration that is applied when that profile is launched.

Features must be exposed only where they are technically compatible with the target Minecraft version and loader. Do not promise identical APIs or identical feature behavior across versions where Minecraft changed the underlying systems.

## Legacy and modern compatibility

The compatibility target is Minecraft Java Edition **1.8.9 through the latest stable release**, including the versions between them. Legacy support must not take priority over modern support, and modern support must not be reduced to a maintenance-only afterthought.

Use version/loader adapters rather than pretending one binary can safely support every Minecraft release:

- **Minecraft 1.8.9:** a dedicated legacy adapter, using the appropriate supported Forge toolchain for the selected feature set.
- **Other legacy and transitional versions:** separate adapters for the loader/version combinations that can be built and maintained reliably.
- **Modern versions:** actively maintained Fabric adapters, with additional loader support considered when it provides a stable, testable user experience.
- **Latest stable Minecraft:** add and validate the latest stable release as part of the compatibility update process.

The version list is a target, not a declaration that all versions are already supported. A version may be marked supported only after its adapter compiles, its metadata is correct, its package installs, and automated compatibility checks pass. Gameplay validation is required before calling a build stable.

## Technical architecture

Minecraft Java Edition mods execute on the JVM. Therefore, a native Rust launcher cannot replace the JVM entrypoint for Fabric/Forge mods.

- **Rust + Tauri:** desktop application backend, secure local operations, installation orchestration, profile state, process management, and shared non-game-specific logic.
- **React + TypeScript:** desktop user interface.
- **Java/Kotlin JVM adapters:** in-game entrypoints and version/loader-specific Minecraft integration.
- **Shared client specification:** common module IDs, setting schemas, keybind definitions, profile/config formats, and capability declarations are versioned independently from adapter code.
- **Installer:** a conventional Windows installer/bootstrapper, separate from the in-game mod and desktop application implementation.

Avoid adding a native Rust/JNI bridge unless profiling demonstrates a real need. It increases packaging and compatibility complexity and is not required for ordinary HUD or menu features.

## Shared module contract

Each module should declare:

- Stable module identifier and display name.
- Category and supported playstyles.
- Version/loader capability requirements.
- Default enabled state and default keybind.
- Typed, validated settings with safe ranges.
- Whether it contributes a HUD widget.
- Configuration migration behavior.
- Automated tests for its shared settings and behavior.

Adapters may implement a module differently when Minecraft APIs differ, but should preserve the same user-facing configuration where practical. Unsupported modules must be clearly unavailable for that version rather than silently doing nothing.

## Performance and quality requirements

- Keep the always-running client lightweight; avoid unnecessary polling, allocations, background threads, and heavyweight dependencies.
- Make optional modules lazy or inactive until enabled where practical.
- Provide sensible defaults for low-memory systems and integrated graphics.
- Do not promise FPS increases without repeatable benchmarks.
- Benchmark startup time, idle memory, and frame-time impact on representative low-end and modern hardware.
- Keep performance features separate from gameplay advantages that would violate server rules.
- Never bundle cheats, authentication bypasses, cracked launch support, or pirated game files.

## Release and compatibility gates

A version/loader target is not release-ready until all applicable gates pass:

1. Dependency resolution and compilation.
2. Unit tests for shared module schemas and configuration migration.
3. Automated tests for version metadata, loader selection, install paths, and package contents.
4. Clean install and upgrade checks that preserve user data.
5. In-game smoke tests for menu opening, module toggles, HUD rendering, keybinds, and config persistence.
6. Performance regression checks against a recorded baseline.
7. Clear release notes describing supported Minecraft versions, loaders, and known limitations.

Hosted CI can validate builds and automated checks, but cannot fully prove GPU behavior, frame pacing, or real gameplay on every machine. Do not label a version stable based on compilation alone.

## Complete rebuild and verification standard

HyPeR Client is undergoing a complete rebuild because development exposed numerous problems, including incomplete integration between the launcher and the game client, unfinished authentication and launch workflows, gaps in legacy-to-modern compatibility, and defects found by automated checks. The existing architecture needs a consistent, testable foundation before more features are layered onto it. The rebuild tracker starts at 0%; this is a fresh engineering baseline and does not erase repository history or imply that earlier work was lost. Existing implementations must be audited and either retained with evidence, refactored, or replaced.

The goal is a complete, stable, and error-free product with zero known defects at release. Every subsystem must have explicit acceptance criteria and pass its applicable automated tests, security checks, data-preservation checks, compatibility builds, and in-game smoke tests. Compilation alone is insufficient. Do not claim the product is error-free until all required gates have passed. Absolute freedom from every possible undiscovered defect cannot be guaranteed honestly, but every defect found by the required verification must be fixed before release.

## Current repository status (honest baseline)

The repository contains a Tauri/React launcher foundation and one Fabric client-mod implementation targeting Minecraft 1.21.4. The modern mod now has a registry-backed module center, live search, category filters, clickable module toggles, Auto Sprint, and a HUD for keystrokes, FPS, coordinates, and multiplayer ping. Module/HUD settings persist in the existing configuration file, with migration support for the original flat HUD-position format. The workflow still builds the 1.21.4 Fabric mod only; no legacy adapter is implemented yet.

The launcher now includes local persistent server add/list/remove commands with input validation. It also has an official Minecraft version-metadata resolver that resolves an exact version from Mojang's manifest, checks the official metadata host, verifies the returned metadata ID, validates the client JAR URL against official Mojang download hosts, validates the SHA-1 checksum shape and non-zero file size, and checks the asset-index metadata URL. The first vanilla provisioning step is implemented: it downloads the exact client JAR, enforces Mojang's declared size and a 256 MiB safety cap, verifies the JAR's ZIP signature and SHA-1 checksum, and stages the JAR together with its version JSON before finalizing the version directory. Existing version directories are preserved rather than overwritten. This is **not** a complete game installation: platform-aware Mojang library metadata resolution is implemented, including OS/architecture/version/feature rule evaluation, native-classifier selection, Maven path validation, and trusted HTTPS-origin checks. The launcher can now download the resolved library artifacts sequentially, verify published SHA-1 hashes and declared sizes, enforce per-file and aggregate download limits, reject unsafe redirects and symlinked destination components, and preserve existing files through staged writes. Legacy artifacts without published checksums are reported as unverified. Official asset-index and asset-object downloads are now implemented with Mojang SHA-1 and size checks, trusted-origin and redirect validation, per-file and aggregate limits, symlink-safe destination checks, and staged writes. Windows native archive extraction is implemented with archive revalidation, ZIP-entry traversal and symlink rejection, extraction limits, and guarded staging. Windows Mojang Java runtime provisioning is now implemented using the official runtime index and platform/component manifests, with per-file SHA-1 and size verification, trusted-host validation, staged installation, and an executable version check before activation. Classpath construction, authenticated arguments, and process supervision are still missing. The repository does **not** yet contain a working end-to-end authenticated Minecraft launch pipeline or a verified 1.8.9 adapter. Do not advertise universal compatibility or feature parity until those pieces are implemented and tested.

## Implementation order

1. Expand the shared module/configuration contract with typed settings, keybinds, and automated migration tests.
2. Expand the modern Fabric implementation and its automated tests.
3. Add the dedicated 1.8.9 adapter and compatibility checks.
4. Add intermediate version/loader adapters in maintainable batches.
5. Validate and finish the Windows vanilla provisioning pipeline. The backend now implements verified client JAR and version metadata installation, platform-resolved library downloads, asset-index and asset-object downloads, logging configuration, guarded native extraction, official Mojang Java runtime provisioning, and a one-click preparation command. CI and a real Windows end-to-end run must still confirm the complete path.
6. Complete official Microsoft authentication and secure token storage, then inject authenticated values into the launch plan and supervise game processes. The unauthenticated launch-plan builder now handles version arguments and classpath construction, but deliberately cannot start the game.
7. Connect profile-aware mod activation, dependency resolution, and modpack import/export.
8. Add direct server joining, updater, localization, and final release packaging.
9. Run compatibility and performance gates before marking each target stable.
