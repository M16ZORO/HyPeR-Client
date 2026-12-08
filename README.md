# HyPeR Client

A Windows-first Minecraft: Java Edition launcher and client with an original dark purple/black interface.

## Current development status

An early-access Windows NSIS installer has been produced by CircleCI. This is a development build, not a finished public release. A successful CI run proves only the checks and packaging steps that actually ran; the installer still needs an installation and gameplay test on a Windows PC.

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
- Truly isolated profiles with per-profile versions, mods, memory settings, and game directories.
- Dependency-aware Modrinth installation and modpack import/export.
- Persistent server management, skin preview, and broader in-game module settings.
- End-to-end install, launch, gameplay, update, and uninstall testing on Windows 10 and 11.

## Build and validation

The Windows CI pipeline builds the frontend, runs Rust unit tests, builds the Fabric client mod, and packages the Windows NSIS installer. A green pipeline is not a substitute for testing the installer and launching Minecraft on a real Windows machine.

## Security and compatibility

HyPeR Client will not collect Microsoft passwords, bypass Microsoft authentication, or bundle pirated game files. Users must own Minecraft: Java Edition and sign in through Microsoft's official authentication flow.

The launcher will use official Minecraft metadata and verify downloaded files where checksums are provided. Existing game data must not be deleted during updates or migrations without explicit user confirmation.

## Development, credits, and AI disclosure

The project-specific application code, scripts, build configuration, CI workflow configuration, and project documentation in this repository have been developed with assistance from **ChatGPT by OpenAI**, which has been used as the primary AI coding assistant throughout this development work. The repository's commit history records the changes.

This disclosure does not mean that ChatGPT, OpenAI, or the developers of any dependency own or created the third-party tools listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Tauri, React, TypeScript, Vite, Rust, Fabric, Modrinth, and other upstream projects remain the work of their respective maintainers and contributors and are subject to their own licenses and terms. Human project ownership, review, testing, and release decisions remain the responsibility of the project maintainer.

See [CREDITS.md](CREDITS.md) for the fuller development attribution and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for dependency and trademark notices.

## Contributions

Community help is welcome, including code contributions, testing, bug reports, documentation, UI/UX ideas, and compatibility feedback.

**Want to help?** The developer's Discord contact is listed in [CONTRIBUTING.md](CONTRIBUTING.md). The Discord username will be added there before the public contribution announcement.

Please read the contribution guide before opening a pull request. The repository is currently private while the maintainer prepares it for public release; it has not been made public yet.

## Licensing

Before incorporating third-party launcher code, each dependency and source component will be reviewed for license compatibility. Any GPL-derived component will retain its required notices and corresponding source obligations. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
