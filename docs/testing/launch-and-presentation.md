# Launch targets and installed presentation data

Home resolves only the selected installation's `SimCity.exe`. It never consults the map runtime receipt. Continue city binds the chosen Box ID to a unique region and slot UID, parses that slot's latest snapshot off the UI thread, and uses a frontage executable only when its environment belongs to an installed map capability or the runtime receipt. Normal city saves keep the stock executable. A missing or changed required runtime fails explicitly; it does not silently fall back to stock. No actual game process was started during validation.

Launch work runs in the background with a per-instance pending guard. The returned PID and resolved executable are used for time accounting. Notifications retain the clicked instance's identity even when selection changes during parsing. Passive home detection no longer resolves an unrelated map receipt.

Installed SCMOD records are associated with imported archives by ID, version and exact payload digest/size/role sets. Startup/refresh can recover matching archives from the legacy LocalAppData/FluffyDawn cache. Reimporting the same hash repairs stale records and missing images instead of discarding the freshly verified data.

After a verified archive matches an installed module, presentation records and media are kept under `<game root>/.dawn/presentation/<archive hash>`. This small cache contains author/description/license/avatar/gallery information and images, not another full archive. UI media lookup uses the correct cache root. Presentation remains available if the launcher is moved or its archive cache is missing. Unavailable original metadata is stated explicitly instead of inferred from filenames. Writes do not modify game packages or saves.

Validation:

- `cargo test -p dawn-sdk -p dawn-app -p dawn-ui --lib`
- Set `DAWN_REAL_GAME_ROOT` to opt into the read-only real-installation check and legacy-metadata recovery into a separate workspace sandbox. It verifies Home resolution against the actual root while leaving the real game files/cache unchanged.
- Synthetic tests cover missing/stale/modified runtime receipts, normal versus map saves, Box ID/UID binding, cache repair, portable presentation after archive/media loss, and mismatched payload rejection.

The inspected real installation had a valid `SimCity/SimCity.exe` and a stale receipt referencing a missing frontage executable. Its legacy cache retained the road-builder presentation data that was absent from the installed launcher's cache.
