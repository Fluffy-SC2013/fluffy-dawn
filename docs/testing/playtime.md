# Game state and launcher play time

Dawn and the SCMOD installer use the same exact executable scans for SimCity.exe and the map runtime declared by the installer. A fresh scan checks each supported location in the selected installation, excluding launchers, helpers and other copies of the game. An unreadable matching process is checked again before reporting uncertainty.

The home page displays a painted pause icon and “游戏中” / “In game” while the selected installation is running. This is a status indicator, not an OS process pause command. Launching from Home or Continue city starts a launch wait. Already-running instances cannot be launched again through these controls.

The launcher polls all configured instances off the UI thread, waits for the scan batch, then polls again after 2 seconds. Slow enumeration can take up to 30 seconds. Polls do not overlap. Each observation is timestamped at scan completion, not delayed UI delivery. Each installation has its own timer.

`data/playtime.json` stores per-instance cumulative milliseconds only, using same-directory temporary-file replacement. Restarting the launcher restores totals; accounting resumes after consecutive verified installation observations. On first load, valid legacy history is rewritten without process records while retaining totals. Time while the launcher is closed is not backfilled. Invalid history is preserved and a persistence error is shown.

Dawn counts elapsed time between consecutive running observations of the same installation. The timer keeps only the previous running timestamp and session duration. Missing or unknown samples, observed exits, launcher restarts and gaps over 60 seconds break continuity. A process handoff between polls does not interrupt timing. An exit and restart entirely between samples may count as continuous play.

## Validation

The Windows process_presence integration test uses temporary test programs to check launcher exclusion, installation isolation, PID handoff, map runtime protection and exit.

- `cargo check -p dawn-ui`
- `cargo test -p dawn-app -p dawn-sdk --lib`: identity, instance isolation, unknown/error gaps, oversized gaps, persistence, PID reuse, exits, corrupt history and Windows scanning of the test process itself.
- Manual MSI acceptance: launch from Home; check pause icon, in-game label and increasing counters; switch instances; exit game and verify return to Start game; reopen launcher and verify retained totals; test Continue city. No Computer Use automation or real-game launch was performed during development.

## 官方客户端启动交接

启动请求成功不等于已确认游戏运行。侧栏和启动按钮保留启动等待，最多等待180秒；超时提示尚未检测到启动，后台继续观察。短命启动进程不足4秒不作为稳定运行证据；确认运行后，缺失状态持续4秒才提示退出。扫描失败与未知身份不作退出证据。各实例独立。连续两次确认该安装目录下的游戏在运行时累计时长，进程号变化不影响计时。

回归：cargo test -p dawn-app launch_status。覆盖初始缺失、短命进程、延迟出现、临时缺失、单次退出、超时、超时后出现及实例隔离。EA权限窗口与云同步需实际桌面验收。


## EA PID handoff accounting

Accounting uses the full SDK installation-scoped snapshot, independently of the original spawn PID. EA startup can remove the original PID and later start the real game; consecutive observations of the verified game process now accrue time. Multiple processes count once per installation.

Only observed intervals are credited. EA waiting time, time before Dawn starts observing and previously lost historical intervals are not reconstructed. The running session counter is shown for an observed running instance even if EA changed the launch PID. Idle polls do not rewrite history.

Regression: ea_handoff_counts_new_verified_pid_after_launcher_disappears covers initial launcher exit, delayed new PID, persisted totals, instance isolation, unknown gaps, PID reuse and exit.

Opt-in live check: set DAWN_LIVE_PLAYTIME_ROOT to a currently running installation and run optional_live_installation_observation_accrues_in_temporary_history. It samples twice, stores only temporary test history, verifies increasing/persisted milliseconds and deletes that test directory. It never edits the user playtime file or starts a game.
