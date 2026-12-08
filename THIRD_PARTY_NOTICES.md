# Third-party notices

HyPeR Client uses or integrates with the following third-party projects. Their names, logos, and trademarks belong to their respective owners. Exact dependency versions are recorded in \`package-lock.json\`, \`src-tauri/Cargo.lock\`, and the Gradle build files.

## Direct application and build dependencies

| Project | Purpose | License / terms |
|---|---|---|
| Tauri, \`@tauri-apps/api\`, \`@tauri-apps/cli\`, and \`tauri-build\` | Desktop runtime, JavaScript API, CLI, and build integration | MIT OR Apache-2.0 |
| React and React DOM | User interface | MIT |
| Vite and \`@vitejs/plugin-react\` | Frontend development and production build | MIT |
| TypeScript | Type checking and JavaScript tooling | Apache-2.0 |
| Lucide React | Interface icons | ISC |
| Serde and Serde JSON | Rust serialization | MIT OR Apache-2.0 |
| Reqwest | Rust HTTP client | MIT OR Apache-2.0 |
| sha2 | Download integrity verification | MIT OR Apache-2.0 |
| Fabric Loader | Minecraft mod loader API | See the upstream license for the pinned release |
| Fabric API | Minecraft client API | See the upstream license for the pinned release |
| Fabric Loom | Fabric Gradle build plugin | See the upstream license for the pinned release |
| Yarn mappings | Minecraft development mappings | CC0-1.0 |
| Gradle | Fabric mod build system | Apache-2.0 |
| NSIS | Windows installer generation | zlib/libpng license, with separate terms for optional compression modules |

The table lists the direct dependencies and build tools used by this repository. Their transitive dependencies are not individually reproduced in this short notice; consult the lockfiles and the corresponding upstream license files before redistributing a release.

## External services and game content

| Project / service | Purpose | License / terms |
|---|---|---|
| Mojang / Minecraft | Official version metadata, game files, and Minecraft Java Edition | Mojang/Microsoft terms and Minecraft EULA apply. The launcher must not redistribute proprietary game files. |
| Modrinth | Mod discovery and file distribution | Modrinth platform terms and each individual mod project's license apply. |
| Fabric Maven and metadata services | Fabric installer and loader metadata | Upstream Fabric project terms apply. |

## Upstream project pages

- Tauri: https://tauri.app/
- React: https://react.dev/
- Vite: https://vite.dev/
- TypeScript: https://www.typescriptlang.org/
- Lucide: https://lucide.dev/
- Serde: https://serde.rs/
- Reqwest: https://docs.rs/reqwest/
- RustCrypto SHA-2: https://github.com/RustCrypto/hashes
- Fabric: https://fabricmc.net/
- Yarn mappings: https://github.com/FabricMC/yarn
- Gradle: https://gradle.org/
- NSIS: https://nsis.sourceforge.io/License
- Modrinth: https://modrinth.com/

## Minecraft trademark notice

Minecraft is a trademark of Mojang Studios. HyPeR Client is an independent, unofficial project and is not affiliated with, endorsed by, or sponsored by Mojang Studios or Microsoft.

## Mod and resource notice

Mods, modpacks, resource packs, and other third-party content retain their own authorship and licenses. Users are responsible for reviewing the applicable license and distribution terms before redistributing any third-party content.

## Release checklist

Before publishing a stable installer, regenerate and review a complete software bill of materials (SBOM) for the actual bundled application and installer. Include any additional license texts required by the final transitive dependency tree and installer compression modules.
