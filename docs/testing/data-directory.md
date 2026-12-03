# 数据目录规则与安装器约定

| 运行方式 | 数据根目录 |
| --- | --- |
| 正式 release exe，包括 MSI/NSIS 等安装后的 exe | `<exe 所在目录>\data` |
| 直接运行 debug exe，无标记文件 | `%LOCALAPPDATA%\FluffyDawn` |
| exe 旁存在 `installed.flag` 或 `portable.flag`，包括 debug 构建 | `<exe 所在目录>\data` |

例如安装到 `D:\Games\Dawn` 后，数据目录为 `D:\Games\Dawn\data`。配置、导入的 SCMOD、缓存图片、通知历史和启动器备份共用这个根目录。游戏安装位置和游戏存档位置不受本规则修改。数据目录不依赖当前工作目录或快捷方式的“起始位置”。debug 数据不会自动搬迁到正式安装目录。

MSI 已提供 `scripts/build-msi.ps1` 和 `packaging/windows/dawn.wxs`，支持自选目录，包内只包含程序、运行库、安装标记和许可证。NSIS 尚未提供。安装规则：

- 正式包使用 release 构建；若分发 debug 构建，需在 exe 旁部署 `installed.flag`。
- 按用户选择的目录部署程序，在其下创建 `data`。若使用 `Program Files` 等受限位置，安装器需为运行用户配置 `data` 的读写权限；不要放宽程序二进制目录的权限。
- 更新只替换程序文件，保留 `data`；卸载默认保留数据，清除数据需用户明确选择。
- 不以符号链接或目录联接把 `data` 转移到 AppData，不因数据写入失败而切换目录。

手动验收：

1. 直接运行当前 `target/debug/dawn.exe`，设置页数据目录仍为原来的 LocalAppData 路径。
2. 将 debug exe 复制到独立的可写测试目录，在其旁创建空的 `installed.flag`；启动后数据目录应为该目录下的 `data`，首次引导及设置保存在这里。不要在正在使用的 debug 目录直接切换标记。
3. 正式 release exe 无需标记，在用户选择的测试目录运行时，数据根目录同样是旁边的 `data`。
4. 从其他工作目录或快捷方式启动，数据位置保持不变。
5. 修改主题、语言，导入 SCMOD、产生通知后重启，数据均保留在安装位置；无需启动游戏。
6. 对本次 MSI 包，验证自定义安装盘符、含中文/空格路径、升级保留数据、默认卸载保留数据，以及普通用户对 `data` 的读写权限。
