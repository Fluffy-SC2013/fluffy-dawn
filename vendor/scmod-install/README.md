# Shared SCMOD installer capabilities

## Dawn compatibility patch

This directory vendors the MIT-licensed crates.io release of scmod-install 0.2.7
at commit e98825f5235ec37d8c0bcced495cabd8fec7de56. Cargo applies it locally
under openscp-sdk 0.3.9. The upstream package remains unchanged.

Archive installation selects launcher cards, panel overlays and executable
contracts independently from required capabilities. The native 8K extension
binds its own DLL and configuration. A bundled UI candidate alone does not
activate a provider. Existing launcher cards are merged by template, with map-only Game.js changes published in the priority overlay. Run the installer tests with
`cargo test --locked -p scmod-install -- --test-threads=1`.

## Upstream overview

`scmod-install` is the SDK installation component shared by OpenSCP and Dawn.
It applies native map requirements from verified package bytes and SCMOD
extensions, independently of the manifest's content category.

The runtime and shared UI implementations were migrated from OpenSCP's
`src-tauri/src/distribution/map_runtime.rs`, `map_ui.rs`,
`sc-map::runtime_contract`, `sc-map::identity`, and the existing Python runtime
and archive tools. Executable recognition, the 16 native gates, existing map
cards, unrelated package resources, and the archive ledger remain intact.

Dawn supplies the selected archive, observed game environment and local cache
index to the SDK manager. It pins the requested hash and uses
Catalog::resolve_cached to try installed dependencies before opening additional
archives. The manager validates the graph, stages files, records receipts and
writes the instance lock. Dawn publishes its inventory in the final callback
so a failure rolls back all packages in the graph. The security policy checks
install paths and content. It does not sandbox code loaded by the game.

Presentation images stay outside
GameData. `native_install_name` preserves native load order for content-addressed,
map-priority and picture-filter-priority payloads. Filters use
`openscp.picture-filter-priority-v1` so the installed name retains
`000_0_PictureFilters_` and takes precedence over the launcher menu. Legacy
archives declaring `org.openscp.picture-filters` version 1 receive the same
priority name, allowing reinstall to migrate an old content-addressed file.

The installer capabilities include `org.openscp.bundled-runtime`, `org.openscp.map-runtime` and
`org.openscp.map-ui` and `org.openscp.panel-runtime`, version 1.0.0. They are adapters, not separately installed
mods. The SDK resolves other required mods from installed receipts and verified archives. No content
category is used as an installation allowlist. Save-family targets use the same archive installer and are routed exclusively
to the supplied save root; they must never be copied into SimCityData.

All installer code is Rust. No Python executable, host-side map adapter or
editor frontend is required. Native game deployment is tested on Windows.
Upstream 0.2.7 requires prebuilt runtime dependencies. This local patch retains
the existing SDK adapters for legacy declarations without a bundle. Native 8K
maps still require their pinned DLL and configuration. Map receipts own package bytes and reference the shared native capability.
The reader treats the two fixed native paths in older receipts as shared
references. On update, the new receipt drops their historical file hashes.
The transaction still checks the actual DLL and INI before deployment.
Identical DLL bytes are left in place.
`effective_executable` selects the prepared executable from its hash-checked
receipt; it never launches a game.

The `prepare-map` example stages an actual SCMOD and performs read-only target
preflight. It does not deploy files or launch a process. The integration tests
exercise real map archives against isolated fixtures, including rollback.

Consumers enable `openscp-sdk`'s `distribution` feature and use
`openscp_sdk::distribution::install::archive_install::{prepare_archive, install_archive, Targets}`.
The SDK resolves the versioned installer and all of its dependencies through Cargo.
Hosts supply the game-data/save roots and commit their own inventory in the callback.
The SDK owns archive verification, payload naming/routing, capability preparation,
all native/save file writes, an installation receipt, and rollback.

The same entry accepts building, road, map, runtime, save and mixed content kinds.
Routing follows `files[].target`; no kind-specific installation allowlist exists.
`target:none` presentation/media stays in the archive. Save-family member paths
are preserved beneath a separate new-import directory under the supplied save root.
A save update requires an explicit selected family identity and an exact whole-family
fingerprint (`save_fingerprint`), checked again before commit. This is file-level
installation; it does not invent missing region metadata or claim in-game load acceptance.

The bundled shared-panel compiler is migrated from the frozen OpenSCP runtime
bundle/registry and exact JS/catalog resources. Native map-card edits refresh the
bundle receipt while retaining every patch byte. Old prefix-only edits can be
normalized only if all recorded patch bytes still pass their hashes.

Runtime initialization pins source SHA-256
`2b0aff527baa3aa536aca6c68332c208d1dbd904695f0f985d17d56b128d48ab`
and reconstructs golden SHA-256
`ec73512ead5b540ab0f205b83f0380cf05baf76a9284bef61d2b705e5e61f993`.
The Rust port matches the Python reference's short- and long-branch encodings
byte-for-byte; unknown executables and unsupported native dimensions fail preflight.


Numeric priority and future categories
--------------------------------------
`priority:N` (unsigned 16-bit) installs as `000_NNNNN_OpenSCP_<sha256>.package`.
Native file naming and targets are independent of `content_kinds`. Unknown
classifications and optional extension metadata do not require installer changes.
The existing map/filter-specific policy names are legacy aliases only; new
builders declare generic priority rather than adding another policy per Mod type.

## Updating an installed Mod (0.2.1)

Use the same `prepare_archive` entry for both install and update. Its
`ArchivePlan::event()` exposes the shared `scmod::update::ModInstallEvent`.
`install_archive_with_event` passes that event and the new file list to the host's
inventory callback inside the existing rollback boundary. Upsert inventory by
`event.current.id`; do not uninstall first or create a second identity. The old
`install_archive` entry remains supported and uses the same replacement path.

Only obsolete native files owned exclusively by this Mod are withdrawn. Files
still referenced by another Mod remain; shared runtime/UI providers retain their
existing preparation and validation. Replacements, the SDK receipt and capability
files roll back if commit fails. Hosts must keep their own inventory callback
transactional and publish notifications only after success. Stale registry or
payload preimages stop the operation before writes. Registry admission is bounded
to 4096 receipts, 4 MiB each and 64 MiB total. Existing dependents and declared
conflicts are checked against the incoming version.

New receipts add a canonical revision without changing the v1 receipt format.
Old receipts are accepted; unknown legacy content differences are not invented.
Save-family policy is independent of Mod revision: `save-update` still requires
an explicit target and baseline, while an updated `new-save-import` creates a new
import and leaves the previously played city untouched. An unchanged archive's
existing import retains the existing destination-exists rejection.

Normal write paths call the common `sc-launch` installation-scoped guard,
including runtime/UI application. `ensure_game_closed()` remains only a deprecated
global compatibility entry. Use `ensure_installation_closed(root)` in new hosts.

## Bundled runtime contract (0.2.2)

The extension `org.openscp.bundled-runtime` has version 1. Dependencies are declared
in `files` as `kind: opaque`, `role: bundled-runtime`, `target: none`, beneath
`payload/runtime/`. The archive installer extracts and verifies these members,
rebases the executable, baseline and UI destinations to the selected installation,
and retains the existing transaction and rollback boundary. Do not skip these
members as presentation metadata or build replacements in the host.

The executable's sixteen gates and supported environment set are verified before
deployment. A bundle cannot remove support for already installed environments.
Shared UI files use one fixed name per provider. Matching bytes are reusable;
unknown existing bytes fail as a conflict rather than being overwritten. The
runtime receipt remains the source for `effective_executable`.

## Native maps without executable dependencies

OpenSCP SDK 0.3.5 / scmod-install 0.2.3 advertises bundled-runtime capability 1.1.0. Native map dimensions do not imply an EXE requirement. Data-only maps bundle their shared UI with `runtime: null`; installation neither reads nor generates an EXE. Explicit legacy executable-runtime declarations still receive their existing validation. Consumers such as Dawn must upgrade before accepting capability `>=1.1.0 <2.0.0`.

## Native 8K maps

Use the archive installer with the selected SimCityData. The native 8K capability
1.0.0 resolves only SimCity/d3d9.dll and SimCity/OpenSCP-map-runtime.ini under the
same game root. The DLL is pinned by SHA-256 and the configuration is bound to
the packaged city. Both join the archive transaction and are shared by the instance.
Old R5 declarations without explicit destinations use the same fixed pair.
R6 discovers installed 8K maps at startup and switches terrain sampling when
the active city changes. Installation upgrades the pinned R5 DLL to R6 and
keeps R6 when adding an older map. Unknown DLLs and unrelated configuration
are never replaced. The installer merges city cards into both UI scripts,
including installations with the OpenSCP picture filter or legacy launcher.
Hosts own uninstall and must not delete a shared runtime on removal of one map.

## Compatible native runtime releases

Dawn knows the R5, R6, R7 and R8 hashes. When the native ABI, fixed paths and INI
schema stay compatible, the higher trusted revision wins regardless of
installation order. Unknown libraries are never overwritten. Ordinary mods
do not require native runtime approval.

For an unknown compatible revision, Dawn asks the user to check the DLL's
SHA-256 against an independent publisher source. Approval applies to the exact
contract and digest. Dawn retries the verified transaction and stores approvals
under `%LOCALAPPDATA%\FluffyDawn\native-8k-approvals.json`. The installer never
offers to replace a known pin with different bytes. Specifying
`DAWN_NATIVE_8K_TRUST` disables interactive approval and the per-user catalog.

A release administrator can extend the trusted set without recompiling Dawn.
Set DAWN_NATIVE_8K_TRUST to the absolute path of a protected JSON file outside
the game and mod directories. The file maps exact contract names such as
openscp.native-8k/2027-01-01-r20 to independently verified lowercase SHA-256
digests of compatible DLLs. Do not use an archive-supplied trust file.
Each revision must have a unique hash. An incompatible ABI needs a new adapter.
