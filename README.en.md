[中文](README.md) | **English**

# fluffy-dawn

A third-party launcher for SimCity (2013), built with **Rust + GPUI** and focused on **save management** and **mod management**. It consumes the `.scmod` distribution format from the [OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp) ecosystem and the future `openscp-sdk`.

> Status: preliminary design (2026-12-03). There is no runnable code yet; see [`docs/design/`](docs/design/).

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
- **SDK boundary**: formats, dependencies, and compatibility diagnostics come from `openscp-sdk`; the UI never parses DBPF/EGB/SCMOD binaries.
- **Desktop stack**: Rust (edition 2024) + GPUI; Windows 10/11 x64; offline first.

## Design documents

The design documents are currently written in Chinese:

- [Product design (中文)](docs/design/overview.md): positioning, scope, information architecture, journeys, roadmap
- [Playset design (中文)](docs/design/playsets.md): content library / playset / deployment model, compatibility report, save risk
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

Preliminary design only. No Rust workspace, build scripts, or executable exist yet, so there are no build commands to run.

## License

Planned MIT; a `LICENSE` file will be added before the first release.
