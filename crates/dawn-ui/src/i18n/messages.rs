// Full-message templates only. Captures are never translated or rewritten.
const MESSAGES: &[(&str, &str)] = &[
    (
        "generation {} · {} 个模组 · {} 个播放集 · 活动 无",
        "generation {} · {} mods · {} collections · active None",
    ),
    ("外观已保存 · 深色 / {}", "Appearance saved · Dark / {}"),
    ("外观已保存 · 浅色 / {}", "Appearance saved · Light / {}"),
    (
        "深色 · {}（默认 OpenSCP Blue #0878FE）",
        "Dark · {} (default: OpenSCP Blue #0878FE)",
    ),
    (
        "浅色 · {}（默认 OpenSCP Blue #0878FE）",
        "Light · {} (default: OpenSCP Blue #0878FE)",
    ),
    (
        "尚未生成；安装或手动同步后创建",
        "Not generated yet; created after installation or manual sync",
    ),
    ("无", "None"),
    ("外观已保存 · {} / {}", "Appearance saved · {} / {}"),
    ("文件路径无效", "Invalid file path"),
    (
        "尚未检测到游戏安装目录",
        "Game installation folder not found",
    ),
    ("尚未定位存档目录", "Save folder not found"),
    (
        "`.scp` 目录尚未生成",
        "The .scp folder has not been created yet",
    ),
    (
        "游戏正在运行，请先关闭 SimCity 再写入 .scp",
        "Close SimCity before writing .scp metadata",
    ),
    ("游戏根目录不可用：{}", "Game folder unavailable: {}"),
    ("读取 .scp 失败：{} ({})", "Failed to read .scp: {} ({})"),
    ("无法同步 .scp", "Could not sync .scp"),
    (
        "已写入 .scp 元数据 · generation {}",
        "Wrote .scp metadata · generation {}",
    ),
    ("已同步 .scp", "Synced .scp"),
    (
        "{} 个模组 · {} 个播放集 · generation {}",
        "{} mods · {} collections · generation {}",
    ),
    ("写入 .scp 失败：{} ({})", "Failed to write .scp: {} ({})"),
    ("写入 .scp 失败", "Failed to write .scp"),
    ("无法安装原生 package", "Could not install native package"),
    (
        "游戏正在运行，请先关闭 SimCity",
        "Close SimCity before continuing",
    ),
    ("请选择 .package 文件", "Select a .package file"),
    ("目标文件夹不可用：{}", "Destination folder unavailable: {}"),
    (
        "目标文件夹必须位于游戏安装目录内",
        "The destination must be inside the game installation folder",
    ),
    (
        "请选择 SimCityData、SimCityUserData 或它们的子目录",
        "Select SimCityData, SimCityUserData, or a subfolder",
    ),
    ("目标文件夹不合适", "Invalid destination folder"),
    (
        "不能把 package 安装到 .scp 元数据目录",
        "Packages cannot be installed into the .scp metadata folder",
    ),
    ("源文件没有文件名", "The source file has no filename"),
    (
        "目标已存在同名文件：{}",
        "A file with this name already exists: {}",
    ),
    ("读取源文件失败：{}", "Failed to read source file: {}"),
    (
        "该 package 已由 Dawn 管理",
        "This package is already managed by Dawn",
    ),
    ("无需重复安装", "Already installed"),
    ("活动播放集不存在", "Active collection not found"),
    ("复制 package 失败：{}", "Failed to copy package: {}"),
    (
        "复制后的 package 校验失败",
        "Copied package failed verification",
    ),
    ("提交 package 失败：{}", "Failed to finalize package: {}"),
    ("已安装原生 package · {}", "Installed native package · {}"),
    (
        "原生 package 已安装，但兼容性未知",
        "Native package installed; compatibility is unknown",
    ),
    (
        "已安装到 {}。原生 package 没有清单、依赖或冲突信息，可能与其他 Mod 或存档不兼容；建议先备份存档。",
        "Installed to {}. Native packages have no manifest, dependency, or conflict information and may be incompatible with other mods or saves. Back up your saves first.",
    ),
    (
        "未找到该原生 package 记录",
        "Native package record not found",
    ),
    (
        "原生 package 没有文件记录",
        "Native package has no file record",
    ),
    (
        "创建原生备份目录失败：{}",
        "Failed to create native backup folder: {}",
    ),
    (
        "备份原生 package 失败：{}",
        "Failed to back up native package: {}",
    ),
    (
        "原生 package 备份校验失败",
        "Native package backup failed verification",
    ),
    (
        "移除原生 package 失败：{}",
        "Failed to remove native package: {}",
    ),
    ("已移除原生 package · {}", "Removed native package · {}"),
    ("原生 package 已移除", "Native package removed"),
    ("文件已备份到 {}", "Files backed up to {}"),
    (
        "原文件不存在，仅清理了 Dawn 的安装记录",
        "The original file is missing; only Dawn's installation record was removed",
    ),
    ("游戏安装", "Game installation"),
    ("未知", "Unknown"),
    (
        "未找到包含 SimCityData 的安装目录。请确认 EA App/Origin 安装位置。",
        "No installation containing SimCityData was found. Check the EA App/Origin installation folder.",
    ),
    ("未找到 SimCity.exe", "SimCity.exe not found"),
    ("区域存档", "Region saves"),
    (
        "未定位到 Documents\\SimCity\\Games",
        "Documents\\SimCity\\Games not found",
    ),
    (
        "尚未接入。SCMOD 安装、依赖求解、冲突扫描、存档写入暂时不可用；当前只读扫描不受影响。",
        "SDK unavailable. SCMOD installation, dependency resolution, conflict checks, and save editing are unavailable. Read-only scanning still works.",
    ),
    (
        "未创建（可选）；路径：{}",
        "Not created (optional); path: {}",
    ),
    ("未创建（未检测到游戏）", "Not created (game not found)"),
    ("游戏侧 .scp", "Game-side .scp"),
    ("待恢复事务", "Pending recovery"),
    (
        "无。当前阶段不修改包集合；`.scp` 元数据写入是显式操作。",
        "None. No package-set deployment is pending; .scp metadata is written only by explicit actions.",
    ),
    ("OpenSCP 安装台账", "OpenSCP installation records"),
    (
        "发现 {} 条记录（只读显示，尚未接管）",
        "Found {} records (read-only; not managed by Dawn)",
    ),
    ("扫描警告", "Scan warning"),
    (
        "目标文件必须位于游戏安装目录内",
        "The destination file must be inside the game installation folder",
    ),
    ("打开文件失败：{}", "Failed to open file: {}"),
    ("读取文件失败：{}", "Failed to read file: {}"),
    ("选择原生 .package 模组", "Choose a native .package mod"),
    ("选择安装目标文件夹", "Choose an installation folder"),
    (
        "设置路径没有父目录",
        "The settings path has no parent folder",
    ),
    (
        "创建配置目录失败：{}",
        "Failed to create configuration folder: {}",
    ),
    ("序列化设置失败：{}", "Failed to serialize settings: {}"),
    ("写入设置失败：{}", "Failed to write settings: {}"),
    ("替换设置失败：{}", "Failed to replace settings: {}"),
    ("提交设置失败：{}", "Failed to save settings: {}"),
    ("存档目录不存在：{}", "Save folder does not exist: {}"),
    ("无法读取存档目录：{}", "Could not read save folder: {}"),
    ("缺少 misc/MetaData", "Missing misc/MetaData"),
    ("misc/MetaData 解析失败", "Could not parse misc/MetaData"),
    ("未发现城市槽位", "No city slots found"),
    ("未发现 state_file_*.egb", "No state_file_*.egb files found"),
    ("{} · 找到 {} 个区域存档", "{} · Found {} region saves"),
    (
        "{} · {}（默认 OpenSCP Blue #0878FE）",
        "{} · {} (default: OpenSCP Blue #0878FE)",
    ),
    (
        "generation {} · {} 个模组 · {} 个播放集 · 活动 {}",
        "generation {} · {} mods · {} collections · active {}",
    ),
    (
        "{} · 来源：{} · {} 个顶层包 · 产品：{}",
        "{} · Source: {} · {} top-level packages · Products: {}",
    ),
    (
        "扫描完成 · {} 个区域存档 · {} 个未登记包",
        "Scan complete · {} region saves · {} unmanaged packages",
    ),
    (
        "就绪 · 已检测游戏 · {} 个区域存档 · {} 个未登记包",
        "Ready · Game found · {} region saves · {} unmanaged packages",
    ),
    (
        "就绪 · 未检测到 SimCity 2013；当前为只读扫描",
        "Ready · SimCity 2013 not found; read-only scanning",
    ),
    ("{} · {} 个警告", "{} · {} warnings"),
    ("32 位注册表", "32-bit registry"),
    ("64 位注册表", "64-bit registry"),
    (
        "Dawn 未登记此依赖，无法识别已有未登记文件",
        "This dependency is not registered with Dawn; existing unmanaged files cannot be identified",
    ),
    ("Mod 已卸载", "Mod uninstalled"),
    ("Mod 已卸载 · {}", "Mod uninstalled · {}"),
    (
        "Mod 文件已被修改，无法安全卸载",
        "Mod files have changed; unable to uninstall safely",
    ),
    (
        "Mod 文件必须位于当前游戏实例中",
        "Mod files must be inside the current game installation",
    ),
    (
        "其他 Mod 也在使用该文件，无法卸载",
        "Another mod uses this file; unable to uninstall",
    ),
    ("内容已移除", "Content removed"),
    (
        "内容库与启用配方；SDK 接入后开放切换",
        "Content library and loadout recipes; switching requires SDK support",
    ),
    (
        "区域存档扫描、体检与目录定位",
        "Scan and inspect region saves and locate their folders",
    ),
    ("卸载失败：{}", "Uninstall failed: {}"),
    (
        "只读环境检查与缺失能力说明",
        "Read-only environment checks and unavailable features",
    ),
    (
        "同名记录不是 SCMOD，无法更新",
        "The existing record is not an SCMOD; unable to update",
    ),
    ("场景 {}", "Scene {}"),
    (
        "城市不属于当前存档身份",
        "The city does not belong to the selected save identity",
    ),
    (
        "城市存档已变化，请重新扫描。",
        "The city save has changed. Scan again.",
    ),
    ("城市槽位不存在", "City slot not found"),
    (
        "外观、路径与集成状态",
        "Appearance, paths, and integration status",
    ),
    ("夜晚", "Night"),
    ("白天", "Day"),
    (
        "存档身份有多个候选：请在实例设置中绑定具体分组；不会合并显示。",
        "Multiple save identities match. Select a group in instance settings; groups will stay separate.",
    ),
    (
        "存档身份未确定：请在实例设置中选择存档身份；不会显示其他分组。",
        "Save identity is unknown. Select an identity in instance settings; other groups are excluded.",
    ),
    (
        "存档身份未确定：请选择可用的游戏实例。",
        "Save identity is unknown. Select an available game instance.",
    ),
    (
        "存档身份绑定冲突：{}，请重新设置实例。",
        "Save identity conflict: {}. Update instance settings.",
    ),
    (
        "存档身份解析失败（{}）：{}",
        "Save identity resolution failed ({}): {}",
    ),
    (
        "安装记录必须位于当前游戏实例中",
        "The installation record must be inside the selected game installation",
    ),
    ("导入 SCMOD", "Import SCMOD"),
    ("就绪", "Ready"),
    (
        "已从当前实例的内容列表移除，可重新导入安装。",
        "Removed from this instance's content list. You can import and install it again.",
    ),
    (
        "已从播放集中移除，可重新安装。文件备份：{}",
        "Removed from collections. You can install it again. File backup: {}",
    ),
    ("已创建游戏进程 · PID {}", "Game process created · PID {}"),
    (
        "已登记文件缺失或哈希不一致",
        "Registered files are missing or their hashes do not match",
    ),
    (
        "已登记版本不符合声明范围",
        "The registered version does not meet the declared requirement",
    ),
    ("常见安装路径", "Common installation paths"),
    ("当前游戏配置", "Current game configuration"),
    (
        "当前版本仅支持 Windows",
        "This version supports Windows only",
    ),
    (
        "扫描本地 package，导入与管理 SCMOD",
        "Scan local packages and import and manage SCMODs",
    ),
    ("无法打开资源管理器：{}", "Could not open File Explorer: {}"),
    (
        "未找到文档目录，无法定位存档",
        "Documents folder not found; unable to locate saves",
    ),
    ("未找到该内容，请重新扫描", "Content not found. Scan again."),
    (
        "模组、存档与播放集概览",
        "Overview of mods, saves, and collections",
    ),
    ("正版", "Retail"),
    ("正版游戏", "Retail game"),
    ("目录扫描", "Folder scan"),
    ("离线版", "Offline edition"),
    ("离线版游戏", "Offline game"),
    (
        "缺少 SDK 安装记录，无法安全更新，请先卸载再安装",
        "SDK installation receipt missing. Uninstall and reinstall to update safely.",
    ),
    ("设置中的手动路径", "Manually configured path"),
    ("诊", "Checks"),
    ("集", "Collections"),
    (
        "该内容已安装，请使用卸载操作",
        "This content is installed. Use Uninstall.",
    ),
    (
        "该城市不属于当前实例的存档身份，请重新扫描。",
        "This city does not belong to the selected instance's save identity. Scan again.",
    ),
    ("路径不存在：{}", "Path does not exist: {}"),
    (
        "选择包含 SimCityData 的游戏目录",
        "Choose a game folder containing SimCityData",
    ),
    ("选择存档目录（Games）", "Choose the save folder (Games)"),
    ("选择自定义实例图片", "Choose a custom instance image"),
    ("SCMOD 已是当前修订", "SCMOD is already at this revision"),
    ("SCMOD 更新成功", "SCMOD updated"),
    ("{} · 游戏进程已退出", "{} · Game process exited"),
    (
        "{} · 请检查 EA 客户端、权限确认或云同步。后台仍会继续检测。",
        "{} · Check the EA client, permission prompt, or cloud sync. Background monitoring will continue.",
    ),
    ("{} 个城市", "{} cities"),
    ("{} 个城市 · {} · {}", "{} cities · {} · {}"),
    (
        "{} 个成员 · {} 个标记为启用",
        "{} members · {} marked as enabled",
    ),
    (
        "{} 个播放集 · 当前实例",
        "{} collections · Current instance",
    ),
    ("{} 个文件", "{} files"),
    ("{} 小时 {} 分 {} 秒", "{}h {}m {}s"),
    ("{} 项内容 · {}", "{} items · {}"),
    ("{} 项正常", "{} checks passed"),
    ("{} 项需关注", "{} checks need attention"),
    ("区域存档 · {}", "Region saves · {}"),
    ("卸载", "Uninstall"),
    ("卸载失败", "Uninstall failed"),
    ("卸载此 Mod？", "Uninstall this mod?"),
    ("可更新", "Update available"),
    ("存档身份", "Save identity"),
    (
        "容器内 package：{} 份 · 一起安装，统一登记为一个 Mod",
        "Bundled packages: {} · Installed and registered as one mod",
    ),
    (
        "将此未安装内容从当前实例的列表中移除？之后仍可重新导入并安装。",
        "Remove this uninstalled content from the current instance's list? You can import and install it again.",
    ),
    ("尚未检测到游戏启动", "Game startup not detected yet"),
    (
        "已知版本备注会应用对应的本机分类；手动选择优先。多个同类分组不会合并，此选择不代表已验证游戏当前账号。",
        "Known edition notes select the local browsing policy. Manual selection takes priority. Groups stay separate; this does not verify the active game account.",
    ),
    ("已选模组：{}", "Selected mods: {}"),
    ("强制移除", "Force remove"),
    ("扫描根：{}", "Scan root: {}"),
    ("显示 {}–{} / {} 项", "Showing {}–{} / {} items"),
    ("更新 {}", "Updated {}"),
    ("更新到当前实例", "Update in current instance"),
    ("正在启动 · ", "Starting · "),
    ("游戏", "Game"),
    ("游戏中 · ", "In game · "),
    ("游戏已成功退出", "Game exited successfully"),
    ("移除此内容？", "Remove this content?"),
    ("设置文件：{}", "Settings file: {}"),
    (
        "请重新选择当前实例中的模组。",
        "Select the mod again in the current instance.",
    ),
    (
        "默认 Dawn Blue · 当前 {}",
        "Default: Dawn Blue · Current: {}",
    ),
    (
        "卸载可能影响使用此 Mod 的存档，导致内容丢失或无法正常加载。它也会从所有播放集中移除，之后仍可重新安装。",
        "Uninstalling may affect saves using this mod, causing missing content or loading failures. It will be removed from all collections. You can install it again.",
    ),
    (
        "Dawn 暂停安装：清单声明的 Mod 依赖或安装器能力尚未核实。这不是 SDK 对地图可用性的判定。具体原因如下。",
        "Dawn paused installation because declared mod dependencies or installer capabilities could not be verified. This is not an SDK compatibility verdict. Details follow.",
    ),
    (
        "已接入 OpenSCP SDK 0.3.3：SCMOD 校验、展示媒体、声明依赖检查、存档信息与游戏启动。存档编辑和播放集切换尚未开放。",
        "OpenSCP SDK 0.3.3 integrated: SCMOD verification, presentation media, declared dependencies, save metadata and game launch. Save editing and collection switching are not enabled.",
    ),
    ("游戏目录不可用", "Game folder unavailable"),
    ("游戏程序不存在", "Game executable not found"),
    ("请选择游戏实例", "Select a game instance"),
];

pub(super) fn translate(text: &str) -> Option<String> {
    // The status itself contains separators; split this wrapper from the right.
    if let Some((status, count)) = text
        .strip_suffix(" 个警告")
        .and_then(|s| s.rsplit_once(" · "))
    {
        if count.parse::<usize>().is_ok() {
            let status = translate(status).unwrap_or_else(|| status.to_owned());
            return Some(format!("{status} · {count} warnings"));
        }
    }
    for &(zh, en) in MESSAGES {
        let parts: Vec<_> = zh.split("{}").collect();
        if parts.len() == 1 {
            if text == zh {
                return Some(en.to_owned());
            }
            continue;
        }
        let Some(mut rest) = text.strip_prefix(parts[0]) else {
            continue;
        };
        let mut captures = Vec::new();
        let mut matched = true;
        for (index, delimiter) in parts.iter().enumerate().skip(1) {
            if delimiter.is_empty() && index + 1 == parts.len() {
                captures.push(rest);
                rest = "";
            } else if let Some(offset) = rest.find(delimiter) {
                captures.push(&rest[..offset]);
                rest = &rest[offset + delimiter.len()..];
            } else {
                matched = false;
                break;
            }
        }
        if !matched || !rest.is_empty() {
            continue;
        }
        let mut result = String::new();
        let mut english = en.split("{}");
        result.push_str(english.next().unwrap_or_default());
        for (index, (capture, suffix)) in captures.iter().zip(english).enumerate() {
            // This capture is a launcher status, not a filename or user label.
            if zh == "{} · {} 个警告" && index == 0 {
                result.push_str(&translate(capture).unwrap_or_else(|| (*capture).to_owned()));
            } else {
                result.push_str(capture);
            }
            result.push_str(suffix);
        }
        return Some(result);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn message_templates_preserve_all_dynamic_fields() {
        for &(zh, en) in MESSAGES {
            assert_eq!(
                zh.matches("{}").count(),
                en.matches("{}").count(),
                "Template mismatch: {zh}"
            );
            let input = zh.replace("{}", "玩家路径/原版体验.package");
            let expected = en.replace("{}", "玩家路径/原版体验.package");
            assert_eq!(translate(&input), Some(expected), "Template failed: {zh}");
        }
    }
}

pub(super) fn static_translation(text: &str) -> Option<&'static str> {
    MESSAGES
        .iter()
        .find(|(zh, _)| *zh == text && !zh.contains("{}"))
        .map(|(_, en)| *en)
}
