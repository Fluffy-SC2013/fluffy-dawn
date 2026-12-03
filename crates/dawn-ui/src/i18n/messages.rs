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
];

pub(super) fn translate(text: &str) -> Option<String> {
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
        for (capture, suffix) in captures.iter().zip(english) {
            result.push_str(capture);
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
