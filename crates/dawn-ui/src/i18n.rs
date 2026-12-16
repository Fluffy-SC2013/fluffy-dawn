use std::cell::Cell;
thread_local! { static ENGLISH: Cell<bool> = const { Cell::new(false) }; }
pub fn set_locale(locale: &str) {
    ENGLISH.set(locale == "en-US");
}
pub fn tr(text: &str) -> &str {
    if !ENGLISH.get() {
        return text;
    }
    match text {
        "缺少配套模组或版本不匹配，请检查模组要求。" => {
            "Check for missing mods or incompatible versions."
        }
        "模组文件已变化，请重新导入。" => "The mod file changed. Import it again.",
        "请在「游戏设置」里重新选择游戏安装文件夹。" => {
            "Select the installation folder again in Game settings."
        }
        "模组安装记录已变化，请重新扫描。" => {
            "Mod records changed. Rescan your game."
        }
        "已打开" => "Opened",
        "游戏刚打开就异常退出" => "Game closed immediately",
        "没有安装新的模组。" => "No new mods were installed.",
        "请稍后重试。如果仍然失败，请查看详细信息。" => {
            "Try again later. If it keeps failing, check the details."
        }
        "有一条新的操作记录。" => "A new activity has been recorded.",
        "请查看详细信息后再继续。" => "Check the details before continuing.",
        "查看通知" => "View notifications",
        "详细信息" => "Details",
        "操作未完成，请检查设置后重试。" => "Check your settings and try again.",
        "请检查文件夹是否可以读写。" => {
            "Check that you can read and write to the folder."
        }
        "这个模组要求指定的游戏版本。未能识别当前版本，请检查游戏安装文件夹。" => {
            "This mod requires a specific game version. We couldn't detect yours. Check your game folder."
        }
        "这个模组不支持当前游戏版本，请选择匹配的模组版本。" => {
            "This mod doesn't support your game version. Choose a compatible mod release."
        }
        "没有找到模组所需的资料片，请检查是否已安装。" => {
            "A required expansion wasn't found. Check that it's installed."
        }
        "这个模组不支持当前游戏平台。" => {
            "This mod doesn't support your game platform."
        }
        "模组与当前游戏不兼容，请核对游戏版本和所需资料片。" => {
            "This mod is incompatible. Check the game version and required expansions."
        }
        "游戏刚打开就退出了，请用原来的快捷方式试一次。" => {
            "The game closed immediately. Try your usual shortcut."
        }
        "没有权限打开文件，请检查文件夹权限。" => {
            "Access denied. Check folder permissions."
        }
        "文件正被占用，请关闭使用它的程序后重试。" => {
            "File in use. Close the app using it and try again."
        }
        "找不到文件，请检查文件位置后重试。" => {
            "File not found. Check its location and try again."
        }
        "磁盘空间不足，请清理空间后重试。" => "Free up disk space and try again.",
        "上次安装中断了，请重新安装。" => {
            "Installation was interrupted. Please reinstall."
        }
        "无法确认游戏文件是否完整，请修复游戏后重试。" => {
            "Unable to verify game files. Repair the game and try again."
        }
        "模组安装失败" => "Mod installation failed",
        "请查看通知详情，确认安装失败的原因。" => {
            "Check the notification details to see why installation failed."
        }
        "模组导入失败" => "Mod import failed",
        "请重新下载模组文件后再导入。" => {
            "Download the mod again and retry importing it."
        }
        "无法导入这个文件" => "Cannot import this file",
        "请选择 .scmod 或 .package 文件。" => "Choose a .scmod or .package file.",
        "请选择其他文件夹" => "Choose another folder",
        "请选择游戏安装文件夹里的模组位置。" => {
            "Choose a mod folder inside the game installation."
        }
        "已切换游戏" => "Game changed",
        "请重新选择要安装的模组。" => "Select the mod to install again.",
        "这个模组已经安装。" => "This mod is already installed.",
        "模组已安装" => "Mod installed",
        "无法确认兼容性，建议先备份存档。" => {
            "Compatibility unknown. Back up your saves first."
        }
        "模组已导入" => "Mod imported",
        "在「我的内容」中选择模组即可安装。" => {
            "Select the mod in My Content to install it."
        }
        "下次启动游戏时生效。" => "Changes take effect next time you start the game.",
        "模组已更新" => "Mod updated",
        "无需更新" => "No update needed",
        "已安装的版本和导入的版本相同。" => {
            "The installed and imported versions match."
        }
        "正在安装模组" => "Installing mod",
        "正在检查游戏文件，请稍候。" => "Checking game files. Please wait.",
        "正在检查文件" => "Checking files",
        "模组卸载失败" => "Could not uninstall mod",
        "请重新扫描模组后再试。" => "Scan your mods again and retry.",
        "检测到 SimCity 正在运行，请退出游戏后重试。" => {
            "SimCity is running. Exit the game and retry."
        }
        "未能确认当前游戏是否已退出。请稍后重试，或在通知详情中查看程序名。" => {
            "Could not confirm whether this game has closed. Retry shortly or check notification details for the program name."
        }
        "暂时无法读取游戏状态，请稍后再试。" => {
            "Could not check game status. Try again shortly."
        }
        "模组文件已被修改。请先备份，再恢复原文件后卸载。" => {
            "The mod file changed. Back it up and restore the original before uninstalling."
        }
        "找不到安装记录，请重新扫描模组。" => {
            "Installation record missing. Scan your mods again."
        }
        "模组已卸载" => "Mod uninstalled",
        "需要时可以重新安装。" => "You can reinstall it later.",
        "需要时可以重新导入。" => "You can import it again later.",
        "请换一张图片重试。" => "Try another image.",
        "请检查名称和所选模组后重试。" => {
            "Check the name and selected mods, then try again."
        }
        "请刷新播放集后重试。" => "Refresh playsets and try again.",
        "播放集已保存" => "Playset saved",
        "游戏文件没有改变。" => "Game files are unchanged.",
        "播放集已删除" => "Playset deleted",
        "模组文件已保留。" => "Your mod files were kept.",
        "模组列表已更新" => "Mod list updated",
        "可以查看当前游戏的模组了。" => "The selected game's mods are ready to view.",
        "模组列表更新失败" => "Could not update mod list",
        "请检查游戏文件夹是否可以读写。" => {
            "Check that you can read and write to the game folder."
        }
        "无法最小化到托盘" => "Cannot minimize to tray",
        "可以继续使用启动器。" => "You can keep using the launcher.",
        "请检查游戏安装文件夹，或用原来的快捷方式试一次。" => {
            "Check the installation folder or try your usual shortcut."
        }
        "请留意任务栏里的授权或登录提示。" => {
            "Check the taskbar for permission or sign-in prompts."
        }
        "游戏已退出" => "Game closed",
        "现在可以管理模组了。" => "You can manage mods now.",
        "请先在任务栏查看游戏是否正在运行。" => {
            "Check the taskbar to see if the game is running."
        }
        "游戏启动超时" => "Game startup timed out",
        "请用原来的快捷方式试一次。" => "Try your usual shortcut.",
        "仍在等待游戏打开" => "Waiting for the game",
        "扫描完成" => "Scan complete",
        "游戏和存档列表已刷新。" => "Game and save lists refreshed.",
        "已打开文件夹" => "Folder opened",
        "请在文件资源管理器中查看。" => "Check File Explorer.",
        "操作未完成" => "Action failed",
        "需要留意" => "Something needs attention",
        "操作已完成" => "Action completed",
        "可在通知中心查看记录。" => "Check notifications for the record.",

        "找到游戏装在哪儿" => "Find your installed game",
        "先在电脑上安装好 SimCity。打开游戏安装文件夹，看到 SimCityData 就停下，不用点进去。" => {
            "Install SimCity first. Open its installation folder and look for SimCityData. Stop there without opening SimCityData."
        }
        r"比如看到 D:\Games\SimCity\SimCityData，就选 D:\Games\SimCity。" => {
            r"Example: if you see D:\Games\SimCity\SimCityData, choose D:\Games\SimCity."
        }
        "把游戏添加到 Dawn" => "Add your game",
        "点「添加游戏」，给游戏起个名字。在「游戏安装文件夹」旁点「浏览」，选择上一步找到的文件夹。" => {
            "Click Add game. Give it a name, then click Browse next to the installation folder. Choose the folder from step 1."
        }
        "存档文件夹通常不用改。Dawn 会保留游戏和存档原来的位置。" => {
            "Keep the default save folder unless you moved your saves. Dawn leaves your files in place."
        }
        "回到首页，开始游戏" => "Start playing",
        "填好后点「添加游戏」保存。回到首页，点「开始游戏」，留意 Windows 的授权提示。" => {
            "Click Add game to save. On Home, click the play button and check for a Windows prompt."
        }
        "选错了也能改。在首页点「游戏设置」，重新选择文件夹即可。" => {
            "To correct a folder later, open Game settings on Home."
        }
        "要显示哪组存档" => "Save group",
        "找不到自己的城市时，试试切换存档分组。这里只改变 Dawn 显示的存档，不会切换游戏账号。" => {
            "Missing cities? Try another save group. This only changes what Dawn shows, without switching your game account."
        }
        "选择游戏安装文件夹（看到 SimCityData 就停下）" => {
            "Choose the folder containing SimCityData"
        }

        "游戏刚打开就异常退出。请用原来的快捷方式试一次，若仍打不开，请修复游戏。" => {
            "The game closed immediately. Try your usual shortcut. If that fails too, repair the game."
        }
        "存档位置选成了游戏文件夹。请改选「文档」里的 SimCity 下的 Games，或选择你存放城市的文件夹。" => {
            "You selected the game folder for saves. Choose Games under Documents → SimCity or your own save folder."
        }
        "添加游戏" => "Add game",
        "上一步" => "Back",
        "下一步" => "Next",
        "首次使用" => "Getting started",
        "请先添加游戏" => "Add a game first",
        "正在启动游戏" => "Starting game",
        "正在等待游戏打开，请留意 Windows 或 EA 的提示。" => {
            "Waiting for the game to open. Check for prompts from Windows or EA."
        }
        "找不到游戏安装文件夹。请检查硬盘是否已连接，再点「浏览」重新选择。" => {
            "Game folder unavailable. Check the drive connection and click Browse to select it again."
        }
        "选得太深了。请返回上一层，选中能看到 SimCityData 的文件夹。" => {
            "Go up one level and choose the folder containing SimCityData."
        }
        "这里没有 SimCityData。请打开游戏安装文件夹，看到 SimCityData 后直接点「选择文件夹」。" => {
            "SimCityData is missing here. When you see SimCityData, click Select Folder without opening it."
        }
        "找到了 SimCityData，但缺少 SimCity.exe。请检查是否选对了游戏安装文件夹，或修复游戏后重试。" => {
            "Found SimCityData but no SimCity.exe. Check the installation folder or repair your game."
        }
        "游戏文件已变化，请在首页点「重新扫描」后再启动。" => {
            "Game files changed. Rescan on Home before starting."
        }
        "无法打开游戏安装文件夹，请检查读取权限。" => {
            "Check read permissions for the game folder."
        }
        "无法确认游戏是否打开" => "Unable to confirm startup",
        "请先检查游戏是否已在运行，再点首页的「重新扫描」。" => {
            "Check whether the game is running, then click Rescan on Home."
        }
        "等了 3 分钟，仍未找到游戏" => "Game not detected after 3 minutes",
        "请从原来的快捷方式启动一次。如果也打不开，请先修复游戏。" => {
            "Try your usual shortcut. If that fails too, repair the game."
        }
        "暂时无法检查游戏状态" => "Game status unavailable",
        "请查看任务栏是否已有游戏窗口。Dawn 会继续检查，请勿重复启动。" => {
            "Check the taskbar. Dawn is still checking, so please wait before starting again."
        }
        "还没看到游戏打开" => "Still waiting for the game",
        "请检查任务栏里的授权或登录提示。如果游戏一闪就关，请用原来的快捷方式试一次。" => {
            "Check the taskbar for permission or sign-in prompts. If the game closes immediately, try your usual shortcut."
        }
        "已取消 Windows 授权。要启动游戏，请重试并确认授权。" => {
            "Windows authorization was cancelled. Try again and approve the prompt to launch."
        }
        "正在更新游戏文件，请稍后再试。" => {
            "Game files are being updated. Try again shortly."
        }
        "无法打开游戏。请检查文件权限，或用原来的快捷方式试一次。" => {
            "Check file permissions or try your usual shortcut."
        }

        "仅有安装记录；重新导入原始 SCMOD 可补全展示资料。" => {
            "Only the installation record is available. Reimport the original SCMOD to restore presentation details."
        }
        "城市存档已变化，请刷新存档列表。" => {
            "The city save has changed. Refresh the save list."
        }
        "正在启动…" => "Starting…",
        "请在任务栏中切换到游戏窗口。" => {
            "This instance is starting or running. Please wait."
        }
        "未找到游戏主程序，请检查游戏安装文件夹。" => {
            "Game executable not found. Check the game root directory."
        }
        "无法唯一定位城市存档，请刷新存档列表。" => {
            "Could not uniquely locate the city save. Refresh the save list."
        }
        "这座城市需要的地图程序缺失或无法通过检查。请重新安装这张地图的 SCMOD 文件。" => {
            "Map runtime is unavailable. Reinstall the corresponding map SCMOD."
        }
        "滚轮缩放 · 按住拖动平移 · ← / → 翻页 · + / − 缩放 · 0 重置 · Esc 关闭" => {
            "Wheel to zoom · Drag to pan · ← / → browse · + / − zoom · 0 reset · Esc close"
        }
        "存档资金" => "Saved treasury",
        "OpenSCP 蓝" => "OpenSCP Blue",
        "紫罗兰" => "Violet",
        "青绿" => "Teal",
        "绿色" => "Green",
        "琥珀" => "Amber",
        "红色" => "Red",
        "粉色" => "Pink",
        "黎明蓝" => "Dawn Blue",
        "地平线" => "Horizon",
        "日出" => "Sunrise",
        "霓虹" => "Hypr Neon",
        "深海" => "Deep Ocean",

        "其他资源" => "Other resource",
        "城市标识" => "City Box ID",
        "资源标识" => "Resource ID",
        "最小值" => "Minimum",
        "最大值" => "Maximum",
        "总量" => "Total",
        "正值格数" => "Positive cells",
        "负值格数" => "Negative cells",
        "缩小" => "Zoom out",
        "放大" => "Zoom in",
        "重置缩放" => "Reset zoom",
        "未知" => "Unknown",
        "← / → 或左右滑动翻页 · + / − 缩放 · 0 重置 · 滚动查看放大区域 · Esc 关闭" => {
            "← / → or swipe to browse · + / − zoom · 0 reset · scroll to pan · Esc close"
        }
        "存档文件过大，无法预览。" => "The save file is too large to preview.",
        "未找到该城市槽位。" => "This city slot was not found.",
        "未认领的城市槽位不支持预览。" => "Unclaimed city slots cannot be previewed.",
        "存档文件数量过多，无法预览。" => {
            "There are too many snapshot files to preview."
        }
        "存档路径无效或超出区域目录。" => {
            "The snapshot path is invalid or outside the region directory."
        }
        "存档格式无效、损坏或版本不受支持。" => {
            "The save format is invalid, damaged or unsupported."
        }
        "无法读取或解析存档，请检查文件访问权限及格式。" => {
            "Could not read or parse the save. Check file permissions and format."
        }
        "商业代理数" => "Commercial agents",
        "工业代理数" => "Industrial agents",
        "界面资金" => "Displayed treasury",

        "城市地图" => "City map",
        "城市地图 · 根据存档生成，部分建筑可能未显示。" => {
            "City map · Generated from the save. Some buildings may be missing."
        }
        "暂时无法生成城市地图。请确认当前游戏已安装此存档使用的地图，再收起并重新展开详情。" => {
            "City map unavailable. Check that the map used by this save is installed for the selected game, then collapse and reopen the details."
        }
        "煤炭" => "Coal",
        "矿石" => "Ore",
        "石油" => "Oil",
        "地下水" => "Groundwater",
        "土壤污染" => "Ground pollution",
        "辐射" => "Radiation",
        "正在解析其他城市，请稍后重试" => {
            "Other cities are loading; please retry shortly"
        }
        "原始网格数值；色阶 0–65535，负值为洋红色。" => {
            "Raw grid units; scale 0–65535; negatives are magenta."
        }
        "城市槽位" => "City slot",
        "收起" => "Collapse",
        "正在解析城市存档…" => "Reading city snapshot…",
        "存档详情读取失败，收起后展开可重试" => {
            "Could not read save details; collapse and expand to retry"
        }
        "模板" => "Template",
        "居民代理数" => "Residential agents",
        "模拟 tick" => "Simulation tick",
        "创建" => "Created",
        "更新" => "Updated",
        "快照保存" => "Snapshot saved",
        "快照 tick" => "Snapshot tick",
        "资源层数" => "Map layers",
        "环境" => "Environment",
        "脚本版本" => "Script version",
        "位置" => "Position",
        "元数据与快照 tick 不一致；以下图片来自所选最新快照。" => {
            "Metadata and snapshot ticks differ; images use the latest selected snapshot."
        }
        "尚无城市快照，仅显示元数据。" => {
            "No city snapshot yet; showing metadata only."
        }
        "此快照没有可预览的资源图层。" => {
            "This snapshot contains no supported resource layers."
        }
        "资源图显示原始网格分布，不代表地形截图或现实单位。" => {
            "Resource images show raw simulation grids, not terrain screenshots or physical units."
        }
        "游戏已在运行" => "This instance is already running",
        "游戏中" => "In game",
        "检测暂不可用" => "Status unavailable",
        "启动器累计游玩" => "Launcher play time",
        "本次已确认" => "This session confirmed",
        " · 检测暂不可用，计时暂缓" => " · Status unavailable; timing suspended",
        " · 时长记录保存失败" => " · Could not save play time",

        "选择中…" => "Choosing…",
        "选择图片失败" => "Could not select image",

        "播放集更多操作" => "More collection actions",
        "启用此成员" => "Enable this member",
        "启用标记必须属于播放集成员" => {
            "Enabled entries must belong to this collection"
        }
        "保存播放集失败" => "Could not save collection",
        "删除播放集失败" => "Could not delete collection",
        "详情" => "Details",
        "编辑" => "Edit",
        "删除" => "Delete",
        "播放集详情" => "Collection details",
        "配方哈希" => "Recipe hash",
        "依赖已核实" => "Dependencies verified",
        "存在未验证依赖或安装能力" => {
            "Some dependencies or installer capabilities are unverified"
        }
        "依赖未核实" => "Dependencies not verified",
        "标记启用" => "Marked enabled",
        "标记停用" => "Marked disabled",
        "播放集已保存，游戏文件未改变" => "Collection saved. Game files unchanged.",
        "编辑当前启用的播放集" => "Editing the active collection",
        "改名直接保留启用状态。修改成员或启用标记只保存配方，现有加载集合另存为当前游戏配置；游戏文件不变。" => {
            "Renaming keeps this collection active. Changes to members or enabled flags save a recipe; the loaded set is preserved as Current game configuration. Game files stay unchanged."
        }
        "删除只移除这个播放集，模组文件和存档保留。若当前启用，现有加载集合将保留为当前游戏配置。" => {
            "Deleting removes this collection only. Mod files and saves are kept. If active, its loaded set is preserved as Current game configuration."
        }
        "查看详情、编辑成员与启用标记，或删除播放集。保存修改只更新配方，实际文件部署尚未开放。" => {
            "View details, edit members and enabled flags, or delete a collection. Saving updates the recipe only; file deployment is not available yet."
        }

        "安装失败" => "Installation failed",
        "安装中" => "Installing",
        "已安装" => "Installed",
        "重新安装" => "Retry installation",
        "上次安装被中断，请重试" => {
            "The previous installation was interrupted. Try again."
        }

        "Windows 要求提升权限才能启动游戏。继续后，请在系统提示中确认。" => {
            "Windows requires administrator permission to start the game. Continue to review the system prompt."
        }
        "继续启动" => "Continue launch",
        "需要管理员权限" => "Administrator permission required",
        "正版游戏需要管理员权限。是否继续并请求 Windows 授权？取消此对话框或系统授权都不会启动游戏。" => {
            "The retail game needs administrator permission. Continue to Windows authorization? Cancelling either dialog will not start the game."
        }
        "游戏期间" => "While playing",
        "自动收起到托盘" => "Automatically hide to tray",
        "游戏运行后收起到托盘，退出后恢复 Dawn。可随时点击托盘图标返回。" => {
            "Hide Dawn after the game starts and restore it after exit. Click the tray icon to return at any time."
        }
        "预编译运行环境" => "Prebuilt runtime",
        "Runtime dependencies missing / 缺少预编译运行依赖，请使用 OpenSCP 重新打包 SCMOD。" => {
            "Runtime dependencies are missing. Repack this SCMOD with OpenSCP."
        }
        "Shared runtime upgrade conflicts with another installed mod; repack with OpenSCP / 共享运行库升级冲突，请使用 OpenSCP 重新打包。" => {
            "The shared runtime upgrade conflicts with another installed mod. Repack with OpenSCP."
        }
        "地图运行环境适配" => "Map runtime adaptation",
        "共享地图 UI 合并" => "Shared map UI merging",
        "面板运行环境适配" => "Panel runtime adaptation",
        "游戏构建兼容性未验证" => "Game build compatibility unverified",
        "当前 SDK 不支持此版本" => "This SDK does not support the required version",
        "安装时检查依赖与冲突" => {
            "Dependencies and conflicts are checked during installation"
        }
        "已支持" => "Supported",
        "登记版本" => "Registered version",
        "Mod 依赖" => "Mod dependencies",
        "原生 8K 适配" => "Native 8K support",
        "安装器能力" => "Installer capability",
        "共享 SDK 已接入，安装时会校验并适配" => {
            "Shared SDK adapter is available; installation verifies and applies it"
        }
        "当前 SDK 不支持此安装器能力版本" => {
            "This installer capability version is not supported by the current SDK"
        }
        "Dawn 尚未接入自动适配，不是未登记的 Mod" => {
            "Automatic adaptation is not integrated in Dawn; this is not an unregistered mod"
        }

        "通知" => "Notifications",
        "通知中心" => "Notification center",
        "系统" => "System",
        "系统消息" => "System message",
        "状态" => "Status",
        "失败" => "Failed",
        "提示" => "Info",
        "暂无此类通知" => "No matching notifications",
        "本地保留最近 200 条消息" => "The latest 200 messages are stored locally",
        "清空历史" => "Clear history",
        "正在安装 SCMOD" => "Installing SCMOD",
        "正在校验归档、依赖与安装目标，请稍候。" => {
            "Verifying the archive, dependencies and install target. Please wait."
        }
        "SCMOD 安装成功" => "SCMOD installed",
        "SCMOD 安装失败" => "SCMOD installation failed",
        "SCMOD 导入成功" => "SCMOD imported",
        "SCMOD 导入失败" => "SCMOD import failed",
        "安装目标已改变" => "Install target changed",
        "请重新选择当前游戏中的模组再安装。" => {
            "Select the mod in the current instance and try again."
        }
        "游戏进程已启动" => "Game process started",
        "启动游戏失败" => "Game launch failed",
        "大地图兼容性 · 8 km" => "Large map compatibility · 8 km",
        "正在检查" => "Checking",
        "正在读取当前游戏的启动文件和地图。" => {
            "Reading launch files and maps for the selected game."
        }
        "请先选择游戏" => "Select a game",
        "在左侧添加或选择一份游戏，再检查能否安装大地图。" => {
            "Add or select a game in the sidebar to check large map support."
        }
        "暂不建议安装" => "Check the installation folder",
        "未找到与大地图匹配的游戏启动目录。请在游戏设置中重新选择包含 SimCityData 的安装文件夹。" => {
            "The game executable is missing or outside the supported folder. In game settings, select the folder containing SimCityData."
        }
        "暂时无法判断" => "Compatibility unknown",
        "无法确认游戏版本或读取相关文件。请关闭游戏，检查所选安装目录后重新检测。" => {
            "The game version or files could not be checked. Close the game, check the selected folder and try again."
        }
        "可以尝试安装" => "Ready to try installing",
        "未发现图形插件占用大地图入口。请在「模组」中导入大地图，安装时还会检查地图要求和游戏版本。" => {
            "No graphics plug-in occupies the map entry point. Import a large map in Mods. Installation will check the game version and map requirements."
        }
        "安装前需要选择" => "Choose before installing",
        "已有文件占用 d3d9.dll，可能来自图形插件。安装时可取消，或备份后替换。替换会停用原插件，保留原文件可能导致地图只显示中央 2 km。" => {
            "A file already occupies d3d9.dll. Cancel or back it up and replace it during installation. Replacement can disable a graphics plug-in. Keeping it may show only the central 2 km."
        }
        "缺少大地图启动文件" => "Large map support is missing",
        "请关闭游戏，在「模组」中重新安装大地图，完成后重新检测。" => {
            "Close the game, reinstall the large map in Mods and check again."
        }
        "大地图入口已变化" => "Large map entry changed",
        "图形插件可能替换了 d3d9.dll，地图可能只显示中央 2 km。请关闭游戏，在「模组」中重新安装大地图，遇到冲突时先备份再替换。" => {
            "A graphics plug-in may have replaced d3d9.dll. Only the central 2 km may appear. Close the game and reinstall the map in Mods. Back up the conflicting file before replacing it."
        }
        "大地图配置缺失或损坏" => "Missing or invalid map settings",
        "请在「模组」中重新安装大地图以恢复配置。" => {
            "Reinstall the large map in Mods to restore its settings."
        }
        "没有可识别的大地图" => "No compatible large map found",
        "请检查当前播放集是否启用了大地图，必要时在「模组」中重新安装。" => {
            "Check that the map is enabled in the current playset. Reinstall it in Mods if needed."
        }
        "已安装，等待启动验证" => "Installed, awaiting verification",
        "请启动游戏，停在主菜单，再回到这里重新检测。当前文件尚无可用的启动记录。" => {
            "Launch the game, stay at the main menu and check again here. No usable startup report matches the current files."
        }
        "最近一次记录显示已生效" => "Active in the latest report",
        "启动记录显示大地图程序已加载并识别到地图。进入城市前，请确认预览覆盖完整地图。" => {
            "The runtime loaded and detected a large map. Check that the preview covers the full map before entering a city."
        }
        "上次启动未确认生效" => "Last launch did not confirm support",
        "请先不要进入城市或保存。退出游戏，检查图形插件和地图是否启用，然后重新安装大地图。" => {
            "Do not enter a city or save. Exit the game, check graphics plug-ins and the active map, then reinstall the map."
        }
        "大地图已加载，图形插件未加载" => "Map loaded without the graphics plug-in",
        "上次启动使用了系统图形接口。请检查插件是否支持 32 位游戏。" => {
            "The last launch used system graphics. Check whether the plug-in supports 32-bit games."
        }
        "大地图启动文件缺失或已被替换。请在「诊断」中查看大地图兼容性，修复后再启动。" => {
            "Large map support is missing or has changed. Open Help and check Large map compatibility before trying again."
        }
        "声明依赖" => "Declared dependencies",
        "Dawn 未登记" => "Not registered with Dawn",

        "内容操作进行中，请完成后再编辑播放集" => {
            "Wait for the content operation to finish before editing collections"
        }
        "请先在左侧选择游戏" => "Select an available game instance",
        "播放集不存在，请重新扫描" => "Collection not found. Scan again.",
        "副本" => "Copy",
        "播放集配方已保存，尚未启用" => "Collection saved, but not activated",
        "请先添加或选择游戏，再为它创建播放集。" => {
            "Create or select an instance to manage its collections."
        }
        "保存配方，准备下一次游玩" => "Prepare a collection for your next session",
        "可新建、克隆和编辑未启用的播放集。保存只更新配方；实际切换与游戏文件部署尚未开放。" => {
            "Create, duplicate and edit inactive collections. Saving updates the recipe only; activation and game file deployment are not available yet."
        }
        "当前启用" => "Active",
        "未启用" => "Inactive",
        "空播放集" => "Empty collection",
        "编辑配方" => "Edit recipe",
        "编辑播放集" => "Edit collection",
        "克隆播放集" => "Duplicate collection",
        "播放集名称" => "Collection name",
        "给这套组合起个名字" => "Name this collection",
        "选择由 Dawn 管理的已安装模组。未登记的 package 不会被移动；克隆会保留成员的启用标记。" => {
            "Choose installed mods managed by Dawn. Unregistered packages stay in place. Duplicates retain each member's enabled flag."
        }
        "清空选择" => "Clear selection",
        "尚无由 Dawn 管理的模组，可以先保存空播放集。" => {
            "No mods are managed by Dawn yet. You can save an empty collection."
        }
        "只删除播放集配方，模组文件和存档都会保留。" => {
            "Only the collection recipe will be deleted. Mod files and saves will be kept."
        }
        "确认删除配方" => "Confirm deletion",
        "删除配方" => "Delete recipe",
        "播放集配方已删除，文件已保留" => {
            "Collection deleted. Mod files and saves kept."
        }
        "保存后不会自动启用" => "Saving does not activate this collection",
        "保存配方" => "Save recipe",
        "当前游戏已改变，请重新打开播放集编辑器" => {
            "The selected instance changed. Reopen the collection editor."
        }
        "请先关闭游戏，再保存播放集" => "Close the game before changing collections",
        "当前启用的播放集不能编辑或删除，请先克隆" => {
            "Duplicate the active collection before editing it. Active collections cannot be deleted."
        }
        "播放集名称需要 1–80 个字符，且不能包含换行" => {
            "Use 1–80 characters without line breaks or control characters"
        }
        "播放集名称已存在，请换一个名称" => {
            "A collection already has this name. Choose another."
        }
        "播放集数量已达上限（128 个）" => {
            "The limit of 128 collections has been reached"
        }
        "播放集成员重复" => "The collection contains duplicate members",
        "部分模组已移除，请重新打开编辑器" => {
            "Some mods have been removed. Reopen the editor."
        }
        "模组版本已改变，请重新打开编辑器" => {
            "A mod version changed. Reopen the editor."
        }
        "播放集元数据目录必须位于当前游戏中" => {
            "Collection metadata must stay within the selected instance folder"
        }
        "游戏图片缓存校验失败" => "The cached instance image failed verification",
        "图片尺寸过大，请选择不超过 1600 万像素的图片" => {
            "Choose an image with at most 16 million pixels"
        }
        "无法读取图片" => "Could not read the image",
        "请选择 PNG、JPEG 或 WebP 图片" => "Choose a PNG, JPEG or WebP image",
        "图片不能超过 16 MB" => "The image must be 16 MB or smaller",
        "请重新选择自定义游戏图片" => "Choose the custom instance image again",
        "点击 + 选择自定义图片" => "Click + to choose a custom image",
        "资金" => "Funds",
        "开始游戏" => "Play",
        "混合内容" => "Mixed content",
        "运行时模组" => "Runtime mod",
        "道路" => "Road",
        "建筑" => "Building",
        "存档文件夹通常不用改。这里仅决定 Dawn 从哪里读取存档，游戏仍会保存在原来的位置。" => {
            "Keep the default save folder in most cases. This only changes where Dawn looks for saves."
        }
        "安装到当前游戏" => "Install to selected instance",
        "安装目标" => "Install target",
        "在列表里找不到这个游戏" => "Game instance not found",
        "这个游戏已经添加过了，请在左侧选择它。" => {
            "An instance already uses this game folder. Choose another installation."
        }
        "请点「浏览」选择存档文件夹，通常是「文档」里的 SimCity 下的 Games。" => {
            "Choose an absolute path for the save folder"
        }
        "请选择包含 SimCityData 的游戏安装文件夹" => {
            "Choose a game folder containing SimCityData"
        }
        "游戏文件夹不存在" => "The game folder does not exist",
        "请给游戏起个名字，最多 80 个字。" => {
            "Use 1–80 characters for the instance name"
        }
        "请先添加或选择游戏" => "Create or select a game instance first",
        "未选择游戏" => "No instance selected",
        "保存设置" => "Save settings",
        "取消" => "Cancel",
        "Ctrl + Enter 保存" => "Ctrl + Enter to save",
        "从列表移除" => "Remove from list",
        "确认移除" => "Confirm removal",
        "只从 Dawn 列表移除，游戏、模组和存档都会保留。" => {
            "Only the instance registration is removed. Game files, mods and saves are kept."
        }
        "请选能看到 SimCityData 的那一层。不要选 SimCityData 本身，也不要选存档文件夹。" => {
            "Choose the folder containing SimCityData. Do not select SimCityData itself or your save folder."
        }
        "游戏图标" => "Game icon",
        "浏览…" => "Browse…",
        "例如：Documents\\SimCity\\Games" => "e.g. Documents\\SimCity\\Games",
        "看到 SimCityData 后，选当前文件夹" => "Folder containing SimCityData",
        "游戏安装文件夹" => "Game folder",
        "例如：原版 / 离线版 / 测试版" => "e.g. Vanilla / Offline / Testing",
        "版本备注（可选）" => "Version label (optional)",
        "游戏名称" => "Game name",
        "我的 SimCity" => "My SimCity",
        "当前游戏" => "CURRENT GAME",
        "点「+」添加已安装的游戏。" => "Click + to add an installed game.",
        "游戏设置" => "Game settings",
        "已添加的游戏" => "Game instances",
        "小时" => "h",
        "分钟" => "min",
        "← / → 翻页 · Esc 关闭" => "← / → to browse · Esc to close",
        "下一张" => "Next image",
        "上一张" => "Previous image",
        "画廊" => "Gallery",
        "切换（开发中）" => "Switch (in development)",
        "播放集切换尚未开放" => "Collection switching is not enabled",
        "SDK 已接入；成员启停、完整兼容报告与播放集事务切换仍在开发中。" => {
            "The SDK is integrated. Enable/disable controls, full compatibility reports and transactional collection switching are still in development."
        }
        "允许这个模组随游戏运行程序吗？" => {
            "Allow this mod to run a program with the game?"
        }
        "Dawn 无法确认是谁发布了这个程序。不确定来源，请选「取消」。只有信任发布者并核对过下方的文件编号，才继续安装。该程序也会影响其他地图。Dawn 会为当前 Windows 账号记住对这个版本和文件的信任。" => {
            "Dawn cannot verify the publisher. Choose Cancel if you are unsure. Continue only if you trust the publisher and have checked the file ID below against theirs. This program also affects other maps. Dawn remembers this version and file for your Windows account."
        }
        "信任此文件并安装" => "Trust this file and install",
        "要使用新地图的画面文件吗？" => "Use the new map’s graphics file?",
        "游戏里已有同名文件，可能是画面插件安装的。两个文件不能同时使用。" => {
            "Your game already has a file with the same name, possibly from a graphics plug-in. Only one can be used at a time."
        }
        "想玩新地图，选「备份并切换」。Dawn 会先保存原文件。原来的画面效果可能暂时消失，卸载最后一个使用新文件的模组后会自动恢复原文件。" => {
            "To play the new map, choose Back up and switch. Dawn saves the original first. Some visual effects may stop working until Dawn restores the original when you uninstall the last mod using the new file."
        }
        "想保留现在的画面效果，选「保留原文件」。地图会继续安装，但可能无法正常运行。" => {
            "To keep your current effects, choose Keep original. Installation will continue, but the map may not work correctly."
        }
        "原来的画面插件已变化，请重新点击安装。" => {
            "The graphics plug-in changed. Start the installation again."
        }
        "画面插件的备份缺失或已变化。请恢复原备份后重试。" => {
            "The graphics backup is missing or has changed. Restore the original backup and retry."
        }
        "无法备份画面插件。请检查磁盘空间和写入权限，或选择保留原文件。" => {
            "Could not back up the plug-in. Check disk space and permissions, or choose Keep original."
        }
        "无法恢复画面插件，请关闭游戏和画面工具后重试。" => {
            "Close the game and graphics tools, then try restoring the plug-in again."
        }
        "游戏中已有自定义地图配置。请先备份并移出 OpenSCP-map-runtime.ini，再重试。" => {
            "Back up your custom OpenSCP-map-runtime.ini and move it out of the game folder before retrying."
        }
        "安装位置已有同名模组文件。请先备份并移出冲突文件。" => {
            "A different mod file uses the same name. Back it up and move it out of the way."
        }
        "已安装的模组文件被修改过。请先备份并恢复原文件。" => {
            "An installed mod has changed. Back it up and restore the original file."
        }
        "地图和已有画面插件使用同一个文件。请重新安装并选择如何处理。" => {
            "The map and a graphics plug-in share a file. Retry and choose how to handle it."
        }
        "保留原文件" => "Keep original",
        "备份并切换" => "Back up and switch",
        "已取消安装" => "Installation cancelled",
        "正在校验并安装…" => "Verifying and installing…",
        "请稍后重试" => "Please try again later",
        "仅支持 .scmod 和 .package" => "Only .scmod and .package files are supported",
        "显示更多区域" => "Show more regions",
        "更多详情" => "More details",
        "收起详情" => "Hide details",
        "正在校验…" => "Verifying…",
        "导入完成，请查看详情后安装。" => {
            "Imported. Review the details before installing."
        }
        "待安装" => "Ready to install",
        "作者" => "Authors",
        "游戏构建兼容性未验证。安装会检查声明的依赖与冲突。" => {
            "Game build compatibility is unverified. Installation checks declared dependencies and conflicts."
        }
        "目标构建" => "Target builds",
        "安装到游戏（兼容性未知）" => "Install (compatibility unknown)",
        "SCMOD 已安装" => "SCMOD installed",
        "类型来源：SCMOD 清单" => "Type source: SCMOD manifest",
        "开始游戏，或前往城市页面继续指定城市。" => {
            "Start the game, or continue a specific city from Cities."
        }
        "人口" => "Population",
        "市长支持率" => "Mayor rating",
        "继续城市" => "Continue city",
        "已接入 openscp-sdk 0.3.12：SCMOD 导入、头像与画廊、声明依赖检查、存档信息与游戏启动。存档写入和播放集切换尚未开放。" => {
            "OpenSCP SDK 0.3.12 integrated: SCMOD import, avatars and galleries, declared dependency checks, save information and game launch. Save editing and collection switching are not enabled."
        }
        "fluffy-dawn v0.1.0 · OpenSCP SDK 0.2.1 · Windows x64" => {
            "fluffy-dawn v0.1.0 · OpenSCP SDK 0.2.1 · Windows x64"
        }

        "首页" => "Home",
        "模组" => "Mods",
        "存档" => "Cities",
        "播放集" => "Collections",
        "诊断" => "Help",
        "设置" => "Settings",
        "你的下一座城市，从这里开始" => "YOUR NEXT CITY STARTS HERE",
        "明日之城 · 2013" => "Cities of Tomorrow · 2013",
        "▷  开始游戏" => "▷  Play",
        "游戏文件" => "Game files",
        "启动功能尚未接入，你可以先浏览城市与管理内容。" => {
            "Game launch is coming soon. Explore your cities and content below."
        }
        "回到你的城市" => "Your cities",
        "查看全部 →" => "View all →",
        "还没有城市" => "No cities yet",
        "保存一个离线城市后，就能在这里找到它。" => {
            "Save an offline city to see it here."
        }
        "我的游戏组合" => "MY COLLECTION",
        "把喜欢的模组搭配在一起。" => "Bring your favorite mods together.",
        "浏览模组 →" => "Browse mods →",
        "已找到游戏 · 本地内容已更新" => "Game found · Local content refreshed",
        "找不到游戏程序，请点「游戏设置」检查安装文件夹" => {
            "Game not found. Check the installation folder in Settings."
        }
        "重新扫描" => "Scan again",
        "已打开游戏文件夹" => "Game folder opened",
        "openscp-sdk 未接入" => "Preview · SDK unavailable",
        "关闭" => "Close",
        "游戏文件夹中的包" => "Local game packages",
        "只读扫描；未登记包不会被删除或覆盖。" => {
            "Read-only scan. Unmanaged packages are kept intact."
        }
        "导入 .scmod" => "Import .scmod",
        "全部未托管" => "All unmanaged",
        "未托管" => "Unmanaged",
        "SCMOD 管理等待 SDK" => "SCMOD support is coming soon",
        "包" => "Package",
        "SimCityData 中没有额外 .package" => "No additional packages in SimCityData",
        "先检测游戏安装" => "Find your game first",
        "检测到游戏后，这里会列出 SimCityData 顶层的 package。" => {
            "Packages from SimCityData will appear once your game is found."
        }
        "Dawn 管理的原生 Mod" => "Mods managed by Dawn",
        "安装原生 .package" => "Install .package",
        "还没有通过 Dawn 安装原生 package" => "No packages installed through Dawn yet",
        "原生" => "Native",
        "依赖未知" => "Dependencies unknown",
        "定位" => "Show folder",
        "移除" => "Remove",
        "区" => "Region",
        "城" => "City",
        "未识别区域" => "Unknown region",
        "未发现" => "Not found",
        "状态未知" => "Unknown status",
        "备份与恢复" => "Backup and restore",
        "备份选中区域（下一阶段）" => "Back up region (coming soon)",
        "活动" => "Active",
        "新建播放集" => "New collection",
        "克隆" => "Duplicate",
        "切换（需 SDK）" => "Switch (requires SDK)",
        "播放集管理等待 SDK" => "Collection management is coming soon",
        "内容库" => "Library",
        "物化" => "Apply collection",
        "只读检查" => "Environment check",
        "路径" => "Folders",
        "数据目录" => "Data folder",
        "配置文件" => "Settings file",
        "存档根" => "Save folder",
        "外观" => "Appearance",
        "选择明暗外观与喜欢的强调色。" => "Choose your appearance and accent color.",
        "深色" => "Dark",
        "浅色" => "Light",
        "强调色" => "Accent color",
        "主按钮预览" => "Button preview",
        "成功" => "Success",
        "警告" => "Warning",
        "错误" => "Error",
        "恢复默认" => "Reset appearance",
        "游戏文件夹" => "Game folder",
        "存档文件夹" => "Save folder",
        "重新检测" => "Find game again",
        "游戏侧元数据" => "Game metadata",
        "目录" => "Folder",
        "写入 / 刷新 .scp" => "Write / refresh .scp",
        "打开 .scp 目录" => "Open .scp folder",
        "已打开 .scp 目录" => "Opened .scp folder",
        "SCMOD 安装" => "SCMOD installation",
        "依赖 / 冲突" => "Dependencies / conflicts",
        "存档写入" => "Save changes",
        "播放集切换" => "Switch collections",
        "关于" => "About",
        "正常" => "Healthy",
        "不完整" => "Incomplete",
        "不可读" => "Unreadable",
        "打开存档文件夹" => "Open saves folder",
        "已打开区域存档" => "Region folder opened",
        "已打开原生 package 所在目录" => "Package folder opened",
        "v0.1.0 · 只读预览版" => "v0.1.0 · Preview",
        "刷新" => "Refresh",
        "已同步" => "Synced",
        "未创建" => "Not created",
        "版本不支持" => "Unsupported version",
        "校验失败" => "Validation failed",
        "读取失败" => "Read failed",
        "全部未管理" => "All unmanaged",
        "未管理" => "Unmanaged",
        "SimCityData 中没有顶层 .package" => "No packages in SimCityData",
        "兼容性未知" => "Compatibility unknown",
        "打开位置" => "Show folder",
        "已打开存档文件夹" => "Saves folder opened",
        "尚未发现区域存档" => "No cities found",
        "启动游戏并保存一个离线城市后，这里会出现区域卡片。" => {
            "Save an offline city in the game to see it here."
        }
        "已认领" => "Claimed",
        "未认领" => "Unclaimed",
        "部署" => "Deploy",
        "只读诊断" => "Environment check",
        "设置文件" => "Settings file",
        "未检测" => "Not found",
        "打开数据目录" => "Open data folder",
        "已打开数据目录" => "Data folder opened",
        "fluffy-dawn v0.1.0 · 无 SDK 预览版 · Windows x64" => {
            "fluffy-dawn v0.1.0 · Preview · Windows x64"
        }
        "安装、依赖求解、资源重叠与卸载将在 openscp-sdk 接入后启用。当前列表只展示游戏文件夹里已有的 .package。" => {
            "SCMOD management requires the SDK. Existing local packages are shown below."
        }
        "兼容历史存量：原生 .package 没有清单、依赖或冲突信息；安装时由你指定目标文件夹。" => {
            "Legacy packages have no manifest or dependency information. Choose their destination when installing."
        }
        "选择 .package 文件和游戏文件夹内的目标文件夹；Dawn 会记录路径与哈希，并在 .scp 中维护。" => {
            "Choose a .package and its destination inside the game folder. Dawn tracks the file in .scp."
        }
        "区域级备份、恢复与导入导出将在下一阶段接入；当前先保证扫描与目录定位可用。" => {
            "Backup and restore are coming soon. You can browse and open your save folders today."
        }
        "内容库、成员启停、兼容报告与事务切换将在 openscp-sdk 接入后启用。当前只展示默认播放集的骨架。" => {
            "Collection editing and switching require the SDK. Your default collection is shown here."
        }
        "全局、去重，同一 Mod 可保留多个版本。" => {
            "Keep multiple versions of your mods in one library."
        }
        "成员 + 每个播放集的启用状态 + 版本选择。" => {
            "Choose mods and versions for each collection."
        }
        "活动播放集物化为事务式包集合，失败可回滚。" => {
            "Apply a collection safely, with rollback on failure."
        }
        "环境检查仅读取文件系统与注册表，不会更改游戏文件。" => {
            "Environment checks read local files and registry entries."
        }
        "记录安装 Mod、类型、文件路径、依赖与播放集；类似 .minecraft 的索引，不保存游戏内容。" => {
            "An index of installed mods and collections. Game content stays in its original folders."
        }
        "状态：未接入。等待 openscp-sdk 发布后启用 SCMOD 安装、依赖求解、冲突扫描与存档写入。" => {
            "SDK unavailable. SCMOD installation, dependency checks and save editing are coming soon."
        }
        "本地游戏 · 预览版" => "Local game · Preview",
        "浏览本地模组，为城市添加更多可能。" => {
            "Explore local mods and give your cities more possibilities."
        }
        "你的区域和城市，都在这里。" => "All your regions and cities, in one place.",
        "为不同玩法，准备不同的模组组合。" => {
            "Create a mod collection for every way you play."
        }
        "查看游戏环境，找到需要处理的问题。" => {
            "Check your game environment and find issues to resolve."
        }
        "让启动器更适合你。" => "Make this launcher your own.",
        "打开游戏文件夹" => "Open game folder",
        "主题" => "Theme",
        "动效" => "Motion",
        "完整动画" => "Full motion",
        "减少动画" => "Reduced motion",
        "渐变" => "Gradients",
        "柔光" => "Glow",
        "全部" => "All",
        "地图" => "Maps",
        "资产" => "Assets",
        "原版" => "Original",
        "其他" => "Other",
        "我的内容" => "My content",
        "安装 .package" => "Install .package",
        "此分类暂无内容" => "No content in this category",
        "重新扫描，或选择其他分类。未记录具体类型的原生包会归入原版。" => {
            "Scan again or select another category. Native packages without a recorded type appear under Original."
        }
        "排序：文件大小" => "Sort: Size",
        "排序：最近更新" => "Sort: Updated",
        "排序：名称" => "Sort: Name",
        "已登记" => "Registered",
        "每页" => "Per page",
        "上一页" => "Previous",
        "下一页" => "Next",
        "内容详情" => "Content details",
        "类型来源：.scp 元数据" => "Type source: .scp metadata",
        "未记录具体类型，归入原版。" => {
            "No specific type recorded. Classified as Original."
        }
        "版本" => "Version",
        "已打开位置" => "Folder opened",
        "选择内容查看详情" => "Select content to view details",
        "外观预览" => "Appearance preview",
        "你的选择将用于启动器的初始外观。" => {
            "Your choice sets the initial look of the launcher."
        }
        "欢迎使用 Dawn" => "Welcome to Dawn",
        "先选一种语言和喜欢的颜色，让 Dawn 更适合你。" => {
            "Choose your language and a color to make Dawn feel like yours."
        }
        "界面语言" => "Language",
        "主题色" => "Accent color",
        "之后仍可在右上角切换语言，在设置中调整强调色。" => {
            "You can change the language in the upper right and the accent color in Settings later."
        }
        "设置未能保存，请重试" => "Could not save your choices. Please try again.",
        "进入 Dawn" => "Open Dawn",
        "打开" => "Open",
        "档" => "Save",
        "原版体验" => "Vanilla experience",
        "播放集是逻辑配方，不是文件隔离；切换会改变游戏加载的全部包集合。" => {
            "A collection is a loadout, not file isolation. Switching it changes the game's entire active package set."
        }
        "默认主题色来自 OpenSCP #0878FE；强调色切换参考 Horizon。" => {
            "The default accent is OpenSCP #0878FE; accent switching is inspired by Horizon."
        }
        _ => messages::static_translation(text).unwrap_or(text),
    }
}

pub fn is_english() -> bool {
    ENGLISH.get()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switches_and_preserves_user_content() {
        set_locale("en-US");
        assert_eq!(tr("设置"), "Settings");
        assert_eq!(tr("My city"), "My city");
        set_locale("zh-CN");
        assert_eq!(tr("设置"), "设置");
    }
}

thread_local! { static GRADIENTS: Cell<bool> = const { Cell::new(true) }; }
pub fn set_gradients(value: bool) {
    GRADIENTS.set(value);
}
pub fn gradients() -> bool {
    GRADIENTS.get()
}

thread_local! { static GLOW: Cell<bool> = const { Cell::new(true) }; }
pub fn set_glow(value: bool) {
    GLOW.set(value);
}
pub fn glow() -> bool {
    GLOW.get()
}

#[path = "i18n/messages.rs"]
mod messages;
/// Only launcher-owned messages pass through this function; user content stays opaque.
pub fn message(text: &str) -> String {
    if !is_english() {
        return text.to_owned();
    }
    let translated = tr(text);
    if translated != text {
        return translated.to_owned();
    }
    if let Some(translated) = messages::translate(text) {
        return translated;
    }
    // Notification bodies append opaque Mod/instance names on following lines.
    // Translate the launcher error heading without rewriting that appended content.
    if let Some((heading, content)) = text.split_once('\n') {
        let translated = message(heading);
        if translated != heading {
            return format!("{translated}\n{content}");
        }
    }
    text.to_owned()
}
pub fn collection_name(name: &str, builtin: bool) -> String {
    if builtin && name == "原版体验" {
        tr("原版体验").to_owned()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;
    #[test]
    fn every_literal_ui_translation_has_english() {
        set_locale("en-US");
        fn collect_sources(directory: &std::path::Path, source: &mut String) {
            for entry in std::fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    collect_sources(&path, source);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    source.push_str(&std::fs::read_to_string(path).unwrap());
                    source.push('\n');
                }
            }
        }
        let mut source = String::new();
        collect_sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut source,
        );
        for (offset, _) in source.match_indices("tr(") {
            let rest = source[offset + 3..].trim_start();
            let Some(rest) = rest.strip_prefix('"') else {
                continue;
            };
            let text = rest.split('"').next().unwrap();
            if !text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
                continue;
            }
            if matches!(text, "中 / EN" | "中文 / EN") {
                continue;
            }
            assert_ne!(tr(text), text, "Missing English translation: {text}");
        }
    }
    #[test]
    fn builtin_names_are_localized_but_custom_names_are_opaque() {
        set_locale("en-US");
        assert_eq!(tr("打开"), "Open");
        assert_eq!(collection_name("原版体验", true), "Vanilla experience");
        assert_eq!(collection_name("原版体验", false), "原版体验");
        assert_eq!(collection_name("我的城市", false), "我的城市");
        assert_eq!(
            message("已安装原生 package · 我的城市.package"),
            "Installed native package · 我的城市.package"
        );
        assert_eq!(
            message("文件已备份到 D:/存档/城市.package"),
            "Files backed up to D:/存档/城市.package"
        );
        assert_eq!(message("玩家命名，保持原文"), "玩家命名，保持原文");
        set_locale("zh-CN");
        assert_eq!(
            message("已安装原生 package · 我的城市.package"),
            "已安装原生 package · 我的城市.package"
        );
    }
}

/// Resource names/statistics are localized when rendered, never in an async cache.
pub fn resource_name(kind: &str) -> &'static str {
    tr(match kind {
        "coal" => "煤炭",
        "rawOre" => "矿石",
        "crudeOil" => "石油",
        "water" => "地下水",
        "groundPollution" => "土壤污染",
        "radiation" => "辐射",
        _ => "其他资源",
    })
}
pub fn resource_caption(kind: &str, s: &dawn_sdk::ResourceStatistics) -> String {
    format!(
        "{} · {} {:08X} · {} × {} · {} {} · {} {} · {} {} · {} {} · {} {}\n{}",
        resource_name(kind),
        tr("资源标识"),
        s.map_id,
        s.side,
        s.side,
        tr("最小值"),
        s.minimum,
        tr("最大值"),
        s.maximum,
        tr("总量"),
        s.signed_total,
        tr("正值格数"),
        s.positive_cells,
        tr("负值格数"),
        s.negative_cells,
        tr("原始网格数值；色阶 0–65535，负值为洋红色。")
    )
}
pub fn metadata_resource_name(field: &str) -> &str {
    match field {
        "total_Residential" => tr("居民代理数"),
        "total_Commercial" => tr("商业代理数"),
        "total_Industrial" => tr("工业代理数"),
        "simoleons" => tr("资金"),
        "simoleonsForFrontEnd" => tr("界面资金"),
        "mayor_Rating" => tr("市长支持率"),
        "coal" | "rawOre" | "crudeOil" | "water" | "groundPollution" | "radiation" => {
            resource_name(field)
        }
        // Unknown/custom identifiers belong to the save; do not invent meanings.
        _ => field,
    }
}
pub fn save_preview_error(error: &str) -> &'static str {
    tr(match error {
        "正在解析其他城市，请稍后重试" => "正在解析其他城市，请稍后重试",
        "Save input limit exceeded" => "存档文件过大，无法预览。",
        "City slot not found" => "未找到该城市槽位。",
        "Unclaimed city slots cannot be expanded" => "未认领的城市槽位不支持预览。",
        "Too many city snapshot files" => "存档文件数量过多，无法预览。",
        "City snapshot is outside the region directory"
        | "Snapshot resolves outside the city directory" => "存档路径无效或超出区域目录。",
        _ if error.starts_with("save.")
            || error.contains("snapshot filename/header tick mismatch") =>
        {
            "存档格式无效、损坏或版本不受支持。"
        }
        _ => "无法读取或解析存档，请检查文件访问权限及格式。",
    })
}

#[cfg(test)]
mod save_localization_tests {
    use super::*;
    #[test]
    fn all_builtin_resources_metadata_fields_and_failures_have_both_languages() {
        for locale in ["zh-CN", "en-US"] {
            set_locale(locale);
            for kind in [
                "coal",
                "rawOre",
                "crudeOil",
                "water",
                "groundPollution",
                "radiation",
            ] {
                let name = resource_name(kind);
                assert_ne!(name, kind);
                assert_eq!(
                    name.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                    locale == "zh-CN"
                );
            }
            for field in [
                "total_Residential",
                "simoleonsForFrontEnd",
                "simoleons",
                "mayor_Rating",
            ] {
                assert_ne!(metadata_resource_name(field), field);
            }
            for error in [
                "Save input limit exceeded",
                "Unclaimed city slots cannot be expanded",
                "save.invalid: invalid save",
                "OS error 5",
                "正在解析其他城市，请稍后重试",
            ] {
                let message = save_preview_error(error);
                assert_eq!(
                    message
                        .chars()
                        .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                    locale == "zh-CN"
                );
            }
        }
        set_locale("zh-CN");
    }
}

pub fn theme_name(name: &str) -> &str {
    match name {
        "OpenSCP Blue" => tr("OpenSCP 蓝"),
        "Violet" => tr("紫罗兰"),
        "Teal" => tr("青绿"),
        "Green" => tr("绿色"),
        "Amber" => tr("琥珀"),
        "Red" => tr("红色"),
        "Pink" => tr("粉色"),
        "Dawn Blue" => tr("黎明蓝"),
        "Horizon" => tr("地平线"),
        "Sunrise" => tr("日出"),
        "Hypr Neon" => tr("霓虹"),
        "Deep Ocean" => tr("深海"),
        _ => name,
    }
}

#[cfg(test)]
#[path = "i18n/audit.rs"]
mod audit;
