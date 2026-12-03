<p align="center">
  <img src="crates/dawn-ui/assets/dawn-logo.png" alt="DAWN logo" width="160" height="160">
</p>

[中文](README.md) | **English**

# fluffy-dawn

A third-party launcher for SimCity (2013), built with **Rust + GPUI** and focused on **save management** and **mod management**. It consumes the `.scmod` distribution format from the [OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp) ecosystem and the future `openscp-sdk`.

> Status: early implementation (2026-12-03). The Windows preview runs without the SDK and supports local content management, region save scanning, native `.package` installation/removal, and Chinese/English switching. Game launching, SCMOD installation, dependency/conflict checks, playset switching, and save writes are not available yet.

## Available now

On first launch, choose a language and accent color before entering the home page. These initial preferences remain editable from the language control and Settings. Existing users with a valid configuration skip onboarding.

- **Player interface**: an integrated title bar, the complete DAWN logo, a Windows application icon, layouts that fill the window, and a glass-style home card using a game screenshot.
- **Content management**: a combined catalog of scanned files and `.scp` records, with All / Maps / Assets / Mods / Original / Other tabs, a details panel, sorting by name / size / update time, and 10 / 20 / 50 items per page.
- **Classification**: types come from `.scp` `content_kinds`, never filename guesses. Native `.package` files without a recorded specific type appear under Original. Recorded paths are deduplicated against scanned files; a mod with multiple files appears as one item.
- **Native packages**: install a chosen `.package` into a selected game folder and maintain its `.scp` record; removing a Dawn-registered native package keeps a backup. Unregistered files are never silently deleted or overwritten.
- **Saves and environment**: scan regions and cities, inspect their status, open folders, and check the local environment.
- **Language and appearance**: switch between Simplified Chinese and English in the upper right and retain the choice. Dawn Blue `#0878FE` is the default, with light/dark appearance, theme previews, per-theme accent memory, reduced motion, and gradient/glow controls. Ordinary surfaces and notices derive from the selected accent. Some underlying error messages retain their original language.

Playset deployment, automatic save backups, and compatibility reports described below are design goals, not completed features.

## Ecosystem

| Project | Audience | Responsibility |
|---|---|---|
| [fluffy-open-scp](https://github.com/FluffyChi-Xing/fluffy-open-scp) | Mod developers | SimCity 2013 asset workbench; builds and publishes `.scmod` |
| **fluffy-dawn** | Players | Install/manage `.scmod`, back up and import saves, launch the game |

Both share the future `openscp-sdk`: `.scmod` I/O, save I/O, dependency and conflict diagnostics are provided by the SDK. The launcher does not implement its own binary format parsers.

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

## Running

Requirements: Windows 10/11 x64, stable Rust, Visual Studio 2022 (MSVC), and the Windows SDK.

```bash
cargo run -p dawn
```

The first build compiles GPUI dependencies; its duration depends on hardware and build caches. It starts in dark mode with OpenSCP Blue; Settings switches between light/dark and accent colors.

Scanning is read-only. Native package installation/removal writes to the selected game folder and updates `.scp`; these operations are blocked while the game is running. Game launching, SCMOD installation, dependency/conflict checks, playset switching, and save editing are not available yet.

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
