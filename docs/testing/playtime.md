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

## 官方客户端启动交接

启动请求成功不等于已确认游戏运行。侧栏和启动按钮保留启动等待，最多等待180秒；超时提示尚未检测到启动，后台继续观察。短命启动进程不足4秒不作为稳定运行证据；确认运行后，缺失状态持续4秒才提示退出。扫描失败与未知身份不作退出证据。各实例独立。计时仍按原有PID身份验证规则，不把EA客户端等待算作游玩时间。

回归：cargo test -p dawn-app launch_status。覆盖初始缺失、短命进程、延迟出现、临时缺失、单次退出、超时、超时后出现及实例隔离。EA权限窗口与云同步需实际桌面验收。
