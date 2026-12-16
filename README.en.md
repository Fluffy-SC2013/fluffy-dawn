<p align="center">
  <img src="crates/dawn-ui/assets/dawn-logo.png" alt="DAWN" width="112" height="112">
</p>

[简体中文](README.md) | **English**

# fluffy-dawn

Dawn is a third-party Windows launcher for SimCity (2013). Manage maps and mods, check your cities and pick up where you left off, all in one window.

**Current prerelease** [0.2.12-beta.1](docs/releases/0.2.12-beta.1.md) · [Download installers](https://github.com/Fluffy-SC2013/fluffy-dawn/releases) · [Install 8K maps](#installing-8k-maps)

## Screenshots

These screenshots show Dawn in English with sample game, mod and save data. Select any image to see it at full resolution.

| Home · Launch the game and revisit regions | Mods · Filter content and inspect files |
| :--- | :--- |
| [![Home · Launch the game and revisit regions](docs/screenshots/en-US-home.webp)](docs/screenshots/en-US-home.webp) | [![Mods · Filter content and inspect files](docs/screenshots/en-US-mods.webp)](docs/screenshots/en-US-mods.webp) |

| Cities · Check city stats and resume a save | Collections · Organize mods by play style |
| :--- | :--- |
| [![Cities · Check city stats and resume a save](docs/screenshots/en-US-saves.webp)](docs/screenshots/en-US-saves.webp) | [![Collections · Organize mods by play style](docs/screenshots/en-US-playsets.webp)](docs/screenshots/en-US-playsets.webp) |

| Help · Check support for 8 km maps | Settings · Customize colors and motion |
| :--- | :--- |
| [![Help · Check support for 8 km maps](docs/screenshots/en-US-diagnostics.webp)](docs/screenshots/en-US-diagnostics.webp) | [![Settings · Customize colors and motion](docs/screenshots/en-US-settings.webp)](docs/screenshots/en-US-settings.webp) |

## Available now

On first launch, choose a language and accent color before entering the home page. These initial preferences remain editable from the language control and Settings. Existing users with a valid configuration skip onboarding.

- **Custom instance images**: click `+` after the preset icons to choose PNG/JPEG/WebP. Images retain their aspect ratio and are cached; saving the instance preserves the choice across restarts.
- **Game instances**: create an instance with a name, version label, existing game folder and save folder, then select it from the left. Scanning, mod installation, `.scp` and launch targets follow the selected instance. An unavailable instance never falls back to another installation. Removing a registration keeps files intact. Previously configured game paths migrate into an instance; users without an explicit path create one first.
- **Player interface**: an integrated title bar, the complete DAWN logo, a Windows application icon, layouts that fill the window, and a glass-style home card using a game screenshot.
- **Content management**: a combined catalog of scanned files and `.scp` records, with All / Maps / Assets / Mods / Original / Other tabs, a details panel, sorting by name / size / update time, and 10 / 20 / 50 items per page.
- **Classification**: types come from `.scp` `content_kinds`, never filename guesses. Native `.package` files without a recorded specific type appear under Original. Recorded paths are deduplicated against scanned files; a mod with multiple files appears as one item.
- **SCMOD**: import and verify, preview localized names/descriptions, authors, license, avatar, and optional ordered gallery, then explicitly install content-addressed packages into SimCityData and update `.scp`. Presentation images stay in the Dawn cache. Galleries use a 3×3 thumbnail grid; with more than nine images, the ninth tile opens the remaining images in a large viewer. All images can be browsed with the arrow keys; Esc closes the viewer. Installation checks declared dependencies/conflicts and required products; dependencies are not downloaded automatically. Game build compatibility remains unverified.
- **City map** Open a city’s details in Cities to see a map generated from the save and the selected game’s terrain. Select the first thumbnail to zoom in, then use the arrow keys to browse resource layers. Resource layers remain available without matching terrain.
- **Cities and launch**: the SDK supplies region/city names, population, funds, mayor rating, and slot identity. Home launches the main menu; Cities resumes a selected city using its Box ID, never its slot UID. Missing fields remain unknown.
- **Native packages**: install a chosen `.package` into a selected game folder and maintain its `.scp` record; removing a Dawn-registered native package keeps a backup. Unregistered files are never silently deleted or overwritten.
- **Saves and environment**: scan regions and cities, inspect their status, open folders, and check the local environment.
- **Language and appearance**: switch between Simplified Chinese and English in the upper right and retain the choice. Dawn Blue `#0878FE` is the default, with light/dark appearance, theme previews, per-theme accent memory, reduced motion, and gradient/glow controls. Themes set page and card backgrounds. Accents color controls and selections. Switching themes preserves light or dark mode.

Playset deployment, automatic save backups, and compatibility reports described below are design goals, not completed features.

## Ecosystem

| Project | Audience | Responsibility |
|---|---|---|
| [fluffy-open-scp](https://github.com/FluffyChi-Xing/fluffy-open-scp) | Mod developers | SimCity 2013 asset workbench; builds and publishes `.scmod` |
| **fluffy-dawn** | Players | Install/manage `.scmod`, back up and import saves, launch the game |

Both share `openscp-sdk`: `.scmod` I/O, save I/O, dependency and conflict diagnostics are provided by the SDK. The launcher does not implement its own binary format parsers.

## Design highlights

- **Management first**: mods, saves, diagnostics, and playsets work without launching the game; launching is an optional `LaunchProvider`.
- **Content Library / Playset / Deployment**: content is shared globally and may keep multiple versions; a playset is an enablement recipe; a deployment is a transactional package set with rollback.
- **Save safety**: back up affected saves before switching playsets; save-to-package-set associations are classified as known/probable/unknown; warn about save risks before removing content.
- **Theme**: defaults to OpenSCP Blue `#0878FE` with a dark look; supports light appearance and preset accents. System appearance and custom HEX input are not implemented yet.
- **Unified design tokens**: spacing, type, radii, control sizes, and motion come from `dawn-theme`; page switches and hover states use restrained transitions.
- **Game-side index**: keeps a `.scp/` JSON index in the game root for mod names, types, file paths, dependencies, and playsets; it can be rebuilt by the launcher.
- **Native package compatibility**: legacy `.package` files can be installed into a user-chosen folder, with a toast warning that compatibility is unknown; they are tracked as `local.<sha256>` in Dawn and `.scp`, and removal keeps a backup.
- **SDK boundary**: formats, dependencies, and compatibility diagnostics come from `openscp-sdk`; the UI never parses DBPF/EGB/SCMOD binaries.
- **Desktop stack**: Rust (edition 2024) + GPUI; Windows 10/11 x64; offline first.

Collections are stored per instance in `.scp`. Create an empty recipe, choose installed mods registered with Dawn, or duplicate and edit a recipe. Saving does not activate it or move mod files or saves. The active collection can be renamed. Editing its members or deleting it preserves the loaded set as Current game configuration, without deploying or deleting game files. [Manual acceptance cases (中文)](docs/testing/playsets.md).

The notification center filters by mods, game, system and result, keeping the latest 200 messages locally. SCMOD operations show progress and success/failure notifications. Unverified declared dependencies show their registration, version or file status. Users may explicitly continue installation with dependencies left unverified; file verification, path and overwrite protections remain enforced.

Release builds store launcher data in `<installation folder>\data`, including settings, imported content, cached images, notifications and backups. Direct debug builds retain `%LOCALAPPDATA%\FluffyDawn`; an `installed.flag` or `portable.flag` beside the exe also selects the adjacent `data` folder. See [installer requirements and manual checks (中文)](docs/testing/data-directory.md).

## Installing 8K maps

If the map needs a different `d3d9.dll`, choose **Back up and switch** to use the map’s file. Some effects may stop working until Dawn restores the original after you uninstall the last mod using the new file. **Keep original** continues installation, but the map may not work. You can also cancel.

Native 8K maps in the same game folder share one runtime. Dawn recognizes R5 through R12 and can skip intermediate versions. Installing an R11 map upgrades all existing R10 maps to use R11 without reinstalling them. Reinstalling an older map or removing the R11 map keeps R11 while other maps still use it.

For a new compatible release, compare the SHA-256 fingerprint shown by Dawn with one published independently by OpenSCP. Cancel if you cannot verify it. Dawn remembers the exact version and file for your Windows account. It rejects different bytes under a known version and incompatible installer interfaces.

## MSI installer

On a Windows build machine, run `powershell -ExecutionPolicy Bypass -File scripts/build-msi.ps1` for the Chinese installer, or add `-Culture en-US` for English. Packages are written to `target/msi/`. The installation directory is selectable; upgrades and uninstall preserve user data. See [Windows packaging and manual checks](packaging/windows/README.md).

## Running

Requirements: Windows 10/11 x64, stable Rust, Visual Studio 2022 (MSVC), and the Windows SDK.

```bash
cargo run -p dawn
```

The first build compiles GPUI dependencies; its duration depends on hardware and build caches. It starts in dark mode with OpenSCP Blue; Settings switches between light/dark and accent colors.

Scanning is read-only. Native-package installation writes to the game folder and updates `.scp`. SCMOD installation follows the SDK plan for game or save targets, and game-data payloads are recorded in `.scp`; installation is blocked while the game runs. Instances using the same save folder share those saves; instance settings do not redirect the game’s own save writes. Real game launch is tested manually by the user; automated tests inspect launch arguments only. SDK 0.3.12 plans SCMOD naming, installer capabilities, save-family targets and transactional rollback; Dawn validates targets and records game-data payloads. Save editing, collection switching, automatic dependency resolution, and full resource conflict scanning remain unavailable. Successful launch means process creation, not confirmed city loading.

## Design documents

The design documents are currently written in Chinese:

- [Product design (中文)](docs/design/overview.md): positioning, scope, information architecture, journeys, roadmap
- [Playset design (中文)](docs/design/playsets.md): content library / playset / deployment model, compatibility report, save risk
- [Game-side .scp metadata (中文)](docs/design/scp.md): install/dependency/playset index, sync, reconciliation, safety
- [Theme and colors (中文)](docs/design/theme.md): OpenSCP Blue default, accent switching, WCAG contrast
- [Development plan (中文)](docs/design/development-plan.md): backend foundation → SDK wrapper → SQLite → UI
- [Architecture (中文)](docs/design/architecture.md): Rust crate layout, GPUI integration, data model, install/save flows
- [UI and interaction (中文)](docs/design/ui.md): pages, wireframes, interactions, components, copy

## Principles

1. Never write to the game directory while the game is running.
2. Back up affected saves before any package-set change; failures must be recoverable.
3. A playset is a logical recipe, not filesystem isolation; switching it always changes the global package set.
4. Save compatibility is reported as known / probable / unknown; unknown is never treated as safe.
5. Formats, dependencies, and diagnostics follow `openscp-sdk`; the UI does not parse binaries.
6. Never silently delete or overwrite files the player has not registered.

## Roadmap

| Phase | Scope |
|---|---|
| **M0** | GPUI CJK input/rendering/DPI spike; SDK/`scmod` consumer validation; game detection and save-scan prototypes |
| **M1** | Management MVP: content library + default playset, install/remove/enable, save backup/restore, diagnostics; **no game launch required** |
| **M2** | Multiple playsets and switching, compatibility reports, save associations, `LaunchProvider` interface |
| **M3** | Online catalog, playset sharing, SDK save editing, launcher self-update |

## Development status

Dawn uses **Rust + GPUI** and [`openscp-sdk 0.3.12`](https://docs.rs/openscp-sdk/0.3.12) to read saves and handle [OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp) `.scmod` files.

The Rust workspace, GPUI interface, and Windows icon build script are implemented. Design documents still include future features; the Available now section above describes the current scope.

```bash
cargo check --workspace
cargo test -p dawn-app -p dawn-store -p dawn-theme -p dawn-scp -p dawn-platform
```

Tests cover metadata classification, path deduplication, pagination boundaries, appearance settings compatibility, and color contrast, among other logic.

## Contributing

- [Contributing guide](CONTRIBUTING.md): environment, commit convention, PR convention, and test baseline
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Support](SUPPORT.md)

## License

This project is licensed under the [MIT License](LICENSE).
