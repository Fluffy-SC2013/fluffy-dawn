# Game state and launcher play time

Uses OpenSCP SDK 0.3.3 and its installation-scoped process scanner, including renamed map runtimes. Paths and creation times are checked; name prefixes are not used for accounting.

The home page displays a painted pause icon and “游戏中” / “In game” while the selected installation is running. This is a status indicator, not an OS process pause command. Launching from Home or Continue city creates an owned session. Already-running instances cannot be launched again through these controls.

The launcher polls all configured instances off the UI thread, waits for the scan batch, then polls again after 2 seconds. Slow enumeration can take up to 30 seconds. Polls do not overlap. Each observation is timestamped at scan completion, not delayed UI delivery. Switching instances does not change session ownership.

`data/playtime.json` stores per-instance cumulative milliseconds and owned process identities, using same-directory temporary-file replacement. Restarting the launcher restores totals; accounting resumes after consecutive verified installation observations. Surviving spawn identities are checked separately. Time while the launcher is closed is not backfilled. Invalid history is preserved and a persistence error is shown.

The SDK credits only intervals with the same PID and creation time at both endpoints. Unknown scans, PID reuse, restart boundaries and gaps over 60 seconds earn no time. Verified external launches contribute only while observed by Dawn. Unreadable owned process identities are retained for later verification. Displayed time is confirmed process lifetime (including menus and in-game pauses), not active simulation time; initial/final partial polling intervals are conservative.

## Validation

- `cargo check -p dawn-ui`
- `cargo test -p dawn-app -p dawn-sdk --lib`: identity, instance isolation, unknown/error gaps, oversized gaps, persistence, PID reuse, exits, corrupt history and Windows scanning of the test process itself.
- Manual MSI acceptance: launch from Home; check pause icon, in-game label and increasing counters; switch instances; exit game and verify return to Start game; reopen launcher and verify retained totals; test Continue city. No Computer Use automation or real-game launch was performed during development.

## 官方客户端启动交接

启动请求成功不等于已确认游戏运行。侧栏和启动按钮保留启动等待，最多等待180秒；超时提示尚未检测到启动，后台继续观察。短命启动进程不足4秒不作为稳定运行证据；确认运行后，缺失状态持续4秒才提示退出。扫描失败与未知身份不作退出证据。各实例独立。计时仍按原有PID身份验证规则，不把EA客户端等待算作游玩时间。

回归：cargo test -p dawn-app launch_status。覆盖初始缺失、短命进程、延迟出现、临时缺失、单次退出、超时、超时后出现及实例隔离。EA权限窗口与云同步需实际桌面验收。


## EA PID handoff accounting

Accounting uses the full SDK installation-scoped snapshot, independently of the original spawn PID. EA startup can remove the original PID and later start the real game; consecutive observations of the verified game process now accrue time. Launch ownership is retained only for its existing identity/status checks, not as a gate on measurement. Multiple processes do not multiply elapsed time; the SDK tracker requires a stable process identity across observation endpoints.

Only observed intervals are credited. EA waiting time, time before Dawn starts observing and previously lost historical intervals are not reconstructed. The running session counter is shown for an observed running instance even if EA changed the launch PID. Idle polls do not rewrite history unless ownership changes or time is added.

Regression: ea_handoff_counts_new_verified_pid_after_launcher_disappears covers initial launcher exit, delayed new PID, persisted totals, instance isolation, unknown gaps, PID reuse and exit.

Opt-in live check: set DAWN_LIVE_PLAYTIME_ROOT to a currently running installation and run optional_live_installation_observation_accrues_in_temporary_history. It samples twice, stores only temporary test history, verifies increasing/persisted milliseconds and deletes that test directory. It never edits the user playtime file or starts a game.
