# Windows MSI

DAWN 的 x64 MSI 使用正式 release exe，安装位置可由用户选择。中文和英文安装界面分别打包，程序内仍可切换语言。

## 构建

需要 Windows、Rust/MSVC 构建环境、Windows SDK 和 Visual Studio 的 x64 VC143 可再发行文件。WiX 3.14.1 构建工具会下载到被 Git 忽略的 `target/tools/`，下载后检查固定 SHA-256。也可通过 `-WixBin` 指定现有工具目录。

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-msi.ps1
powershell -ExecutionPolicy Bypass -File scripts/build-msi.ps1 -Culture en-US
```

已完成 release 构建时，可使用 `-SkipBuild` 仅重新制作安装包。可用 `-PackageRevision permissions-fix` 给安装包文件名添加修订后缀，避免与旧包混淆。该选项不验证 exe 与源代码的新旧关系，仅适合明确知道构建已更新的开发者。

输出：`target/msi/DAWN-<版本>-x64-<语言>.msi` 及对应 `.sha256`。版本读取 Cargo 元数据。MSI 不包含开发机的配置、缓存、个人游戏路径或存档，不自动启动 Dawn 或游戏。

工具来源：[WiX 3.14.1 官方发行](https://github.com/wixtoolset/wix3/releases/tag/wix3141rtm)。脚本校验的归档哈希与 [Tauri 的 WiX 下载配置](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/msi/mod.rs)一致。

## 安装和数据

- 需要管理员批准，默认安装到 Program Files 下的 DAWN，可在向导中改为其他本地目录。
- 系统要求：64 位 Windows 10 1703 或更新版本。exe 导入的系统 ICU 库由 Windows 提供；[Microsoft ICU 文档](https://learn.microsoft.com/en-us/windows/win32/intl/international-components-for-unicode--icu-)说明其可用版本。
- 包内包含 `dawn.exe`、`installed.flag`、`LICENSE.txt` 和 Microsoft 签名的 x64 `vcruntime140.dll`。运行库来自 Visual Studio 可再发行目录，不需要另行运行 VC 安装器。
- 开始菜单创建 DAWN 快捷方式；应用和控制面板使用项目图标。
- 数据在 `<安装位置>\data`。安装器仅为安装用户授予该子目录的修改权限，保留管理员和 SYSTEM 权限，不开放程序二进制目录的写入权限。
- 升级记住原安装目录。卸载只移除已安装的程序文件和快捷方式，不递归删除 data。自建配置、通知、导入内容和备份保留。
- 当前预览包允许相同三段版本号覆盖升级，因此 WiX 会产生一条 ICE61 提示。其他 ICE 校验仍启用，没有通过禁用校验掩盖错误。正式发版应递增 Cargo 版本。
- 当前包未做代码签名；发布签名需要项目的真实签名证书，构建脚本不生成自签名证书。

## 发布前的模组首次安装回归

在交给社区测试之前，先运行工作区测试并核对安装器和启动库的依赖来源，再使用同一个带 8K 运行库的地图包验证两种首次安装环境。准备三个环境变量，`OPENSCP_FIXTURE` 指向含 SimCityData 的游戏根目录，`OPENSCP_STOCK_EXE` 指向原游戏程序，`DAWN_CONFLICT_MAP` 指向测试用的 SCMOD 文件。只使用可信的本地测试包，测试会在临时目录内确认地图运行库。

```powershell
cargo test --workspace --locked
cargo tree --locked -i scmod-install
cargo tree --locked -i sc-launch
cargo test -p dawn-app --locked first_install_ -- --ignored --test-threads=1
```

最后一条命令应有两项通过。干净目录应直接安装并能卸载。有模拟画面插件的目录应允许保留原文件或备份后切换，卸载后原文件和插件设置应保持完整。测试不启动游戏。缺少样本时应记录未覆盖的场景，不能把跳过当作通过。

另将 `DAWN_SECOND_MAP` 指向另一张使用不同环境编号的 8K 地图。运行 `cargo test -p dawn-app --locked native_maps_both_orders -- --ignored` 以验证两个安装顺序都保留两张地图的文件，并将当前环境切换到最后安装的地图，最终运行库摘要一致，原游戏程序没有变化。

验证共享运行库升级时，将 `DAWN_CONFLICT_MAP` 和 `DAWN_SECOND_MAP` 分别设为不同地图的 R10 和 R11 归档。运行 `cargo test -p dawn-app --locked shared_upgrade_ten_r10_owners -- --ignored`。测试使用一张真实 R10 地图和九条模拟共享记录，安装 R11 地图后再重装 R10、卸载 R11 地图，逐步核对运行库摘要、大小、共享记录及原地图文件。

## 新手独立操作验收

先由开发者从全新配置模拟操作并修复卡点。观察首次使用者时只给左侧任务，右侧由观察者记录。不要提前演示或指路。

| 给玩家的目标 | 观察结果 |
| --- | --- |
| 第一次用 Dawn，打开你的游戏 | 能找到游戏，选错文件夹后能自行改正，能判断游戏是否启动 |
| 把这张地图装到你想玩的游戏里 | 能看出装到哪个游戏，能判断安装是否成功，知道下一步做什么 |
| 想玩新地图，也想以后能用回原来的画面效果 | 能说清每个选项的影响，找到备份选项，卸载后核对原文件已恢复 |
| 不确定下载的东西是否可信，先不装了 | 能识别风险，取消后没有改动游戏文件，能回到原处 |
| 安装没成功，想再试一次 | 不展开技术详情也能知道下一步，能自行重试或安全退出 |
| 找回上次玩的城市并继续游戏 | 能区分游戏和存档，能确认进入了目标城市 |

其他功能同样用玩家目标描述任务。记录版本、起始状态、第一次停住的位置、屏幕提示、是否求助、最终结果。需要提示才能完成算未通过。未实际观察的场景标记为未验证。下面的工程检查单不能代替新手验收。

### 2026-12-16 SDK 0.3.12 回归记录

Windows 隔离目录中，拉斯维加斯实包通过干净安装、卸载、保留模拟画面插件、备份切换和卸载恢复。旧金山与拉斯维加斯交换安装顺序后，两份地图文件摘要正确，当前环境随最后安装的地图切换，两个顺序的最终 DLL 摘要相同。旧版独立程序地图使用含 `org.openscp.map-runtime` 的归档验证。使用原程序的原生 8K 包不会生成独立程序回执。

旧授权记录中的 R9 日期差异曾导致安装中止。修复后，旧记录通过内置摘要校验，错误摘要仍被拒绝。自动化还覆盖了改名程序的进程检查、回执环境不匹配和写入失败回滚。

上表六项新手任务均未验证。没有观察到新手操作，无法记录首次停顿、求助情况或独立完成结果。真实游戏启动、进城、增强启动性能和其他平台也未验证。

## 手动验收

本轮只构建、检查安装数据库及提取文件，不在开发机执行安装/卸载，也不测试游戏启动。

1. 使用中文 MSI，选择 `D:\Apps\DAWN` 或含中文、空格的测试目录安装；确认有目录选择页和 DAWN 开始菜单入口。
2. 正常用户启动 Dawn，在设置页确认数据目录为所选位置下的 `data`，保存语言、主题和实例后退出并重启，确认配置保留。
3. 核对任务栏/开始菜单图标；用英文 MSI 验证英文安装界面。
4. 安装新构建进行覆盖升级：默认路径沿用原值，配置、导入内容和通知历史保持。
5. 从 Windows 的应用列表卸载，确认程序与快捷方式移除，data 中的用户文件保留；重新安装后再次读取配置。
6. 完成模组安装通知、播放集详情/菜单/switch 的回归。游戏启动仍由用户单独验收。

仅当需要静默安装时，可以由用户手动执行：

```powershell
msiexec /i "DAWN-0.2.13-beta.1-x64-zh-CN.msi" INSTALLFOLDER="D:\Apps\DAWN" /qn /l*v install.log
```

`INSTALLFOLDER` 是安装包公开的目录属性。若使用系统账户或其他管理员账户集中部署，需由部署管理员核对最终使用者对 data 的权限。

## data 权限修复记录

旧包在原生 MsiLockPermissionsEx 的 SDDL 中使用了 `[UserSID]`，安装时出现安全描述符解析错误。该字段不支持普通 MSI 属性替换。修复版使用微软文档规定的 `<[%USERDOMAIN]\[%USERNAME]>` 账户格式，仍只为安装用户开放 data 的修改权限。构建脚本拒绝 SDDL 中的普通属性，并用当前账户 SID 替换环境账户模板进行语法检查；这不代替用户的实际安装验收。

参考：[Microsoft FormattedSDDLText](https://learn.microsoft.com/en-us/windows/win32/msi/formattedsddltext)。

修复包验收：重新下载文件名带 `permissions-fix` 的 MSI，选择普通测试目录安装，确认不再报 1943/安全描述符错误；再以普通权限启动 Dawn，验证 data 中主题和语言配置可写、重启后保留。

## MSI 升版规则

应用版本和 MSI 文件名保留完整预发布标识。Windows Installer 的 ProductVersion 只取前三段数字，例如 0.2.13-beta.1 对应 0.2.13。每次重打 MSI（包括内部迭代）都要先递增数字版本，默认递增补丁号。同一次构建的中文和英文安装包共用一个版本。仅修改 beta 序号或文件名后缀不会提升 ProductVersion。
