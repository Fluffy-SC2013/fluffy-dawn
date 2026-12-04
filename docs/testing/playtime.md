# Game state and launcher play time

Uses OpenSCP SDK 0.2.1 / sc-launch 0.1.2. Standard games use the SDK process scanner; renamed map runtimes use an explicit filename query and the SDK identity classifier. Paths and creation times are checked; name prefixes are not used for accounting.

The home page displays a painted pause icon and “游戏中” / “In game” while the selected installation is running. This is a status indicator, not an OS process pause command. Launching from Home or Continue city creates an owned session. Already-running instances cannot be launched again through these controls.

The launcher polls active and owned instances off the UI thread, waits for the scan batch, then polls again after 10 seconds. Slow enumeration can take up to 30 seconds. Polls do not overlap. Each observation is timestamped at scan completion, not delayed UI delivery. Switching instances does not change session ownership.

`data/playtime.json` stores per-instance cumulative milliseconds and owned process identities, using same-directory temporary-file replacement. Restarting the launcher restores totals and verifies surviving owned identities before resuming accounting. Time while the launcher is closed is not backfilled. Invalid history is preserved and a persistence error is shown.

The SDK credits only intervals with the same PID and creation time at both endpoints. Unknown scans, PID reuse, external launches, restart boundaries and gaps over 60 seconds earn no time. Unreadable owned process identities are retained for later verification. Displayed time is confirmed process lifetime (including menus and in-game pauses), not active simulation time; initial/final partial polling intervals are conservative.

## Validation

- `cargo check -p dawn-ui`
- `cargo test -p dawn-app -p dawn-sdk --lib`: identity, instance isolation, unknown/error gaps, oversized gaps, persistence, PID reuse, exits, corrupt history and Windows scanning of the test process itself.
- Manual MSI acceptance: launch from Home; check pause icon, in-game label and increasing counters; switch instances; exit game and verify return to Start game; reopen launcher and verify retained totals; test Continue city. No Computer Use automation or real-game launch was performed during development.
