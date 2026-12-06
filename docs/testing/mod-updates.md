# Mod 更新与实例写入保护

使用 crates.io openscp-sdk 0.3.2 与 Cargo.lock。导入同 ID 的 SCMOD 后，可在详情点击“更新到当前实例”。版本变化或内容变化由 SDK ModInstallEvent 判定；同版本内容更新也受支持。沿用 SDK 的版本方向策略，不根据版本号大小自行判定新旧。

更新复用 install_archive_with_event 的事务：文件、安装 receipt 与 Dawn 库存一起提交，失败回滚。更新保留播放集成员、顺序与启用标记，刷新版本、部署路径和包集合哈希。没有 SDK receipt 的旧库存拒绝直接更新，需先卸载再安装。

写入操作使用 SDK ProcessScanner::for_installation(root).ensure_stopped()。其他目录同名游戏不拦截当前实例；当前实例的原版和改名地图运行程序均拦截。未知身份或扫描失败返回错误，不当作已退出。

验证：
- cargo check -p dawn-ui --locked
- cargo test -p dawn-sdk -p dawn-app
- SDK 合成用例覆盖内容更新、旧文件清理、宿主提交失败回滚、未变化事件、实例目录边界、改名程序和未知身份。
- Dawn 的 registry_sdk_future_and_legacy_filter_install_names_match_host_inventory 可使用 OPENSCP_COMPAT_SCMODS（JSON 路径数组）、OPENSCP_STOCK_EXE 和 OPENSCP_UPDATE_SCMOD 指定初始包与同 ID 更新包。覆盖安装、重复安装、更新、播放集启用标记保留、卸载及重新安装。
- 桌面验收：运行实例 A，向实例 B 更新应成功；向 A 更新应提示游戏运行中。退出 A 后重试更新；检查详情、播放集与通知结果。

## 内容目录与后台状态回归

- 同 Mod ID 的多个归档只显示一项；优先最高语义版本，同版本选择最后导入修订。已安装项保留真实部署路径，更新候选在该条目上显示“可更新”及更新按钮。
- 卸载后按游戏根目录保存移除标记，刷新、重启不重新展示缓存；重新导入清除当前实例的移除标记，其他实例独立。
- 所有配置实例在后台约每 2 秒按 SDK 安装目录扫描，独立于当前页和选中实例；Running 到 NotRunning 显示带实例名的退出 toast，Unknown 不视为退出。

## 排除游戏自带包

dawn-platform 扫描 SimCityData 时按 packages.rs 的 STOCK_PACKAGES 精确名单排除原版包，忽略大小写。不使用 SimCity_ 前缀过滤；例如 SimCity_SkipIntroMovie_v2.package 和 SimCity_App_Custom.package 仍作为额外包保留。只排除扫描结果，不修改游戏文件。

cargo test -p dawn-platform 验证全部名单、大小写、相似名称及第三方包。设置 DAWN_STOCK_SCAN_DIRS 为 Windows 分号分隔的 SimCityData 目录，可进行真实安装目录只读扫描验证。
