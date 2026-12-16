//! Only trusted copy is allowed on the compact surfaces. Keep the original
//! notification intact for on-demand diagnostics and locale changes.
use super::*;

pub(super) struct Notice {
    pub title: String,
    pub description: String,
    pub has_details: bool,
}

fn reason(raw: &str) -> Option<&'static str> {
    let first = raw.lines().next()?.trim();
    if first.starts_with("Unrecognized SimCity/d3d9.dll") {
        return Some("地图和已有画面插件使用同一个文件。请重新安装并选择如何处理。");
    }
    match first.split(':').next()? {
        "graphics_file_changed" => return Some("原来的画面插件已变化，请重新点击安装。"),
        "graphics_backup_invalid" => {
            return Some("画面插件的备份缺失或已变化。请恢复原备份后重试。");
        }
        "graphics_backup_failed" => {
            return Some("无法备份画面插件。请检查磁盘空间和写入权限，或选择保留原文件。");
        }
        "graphics_restore_failed" => return Some("无法恢复画面插件，请关闭游戏和画面工具后重试。"),
        "Existing OpenSCP-map-runtime.ini has unknown settings" => {
            return Some(
                "游戏中已有自定义地图配置。请先备份并移出 OpenSCP-map-runtime.ini，再重试。",
            );
        }
        "Native destination already owned by different bytes" => {
            return Some("安装位置已有同名模组文件。请先备份并移出冲突文件。");
        }
        "Installed package changed" => {
            return Some("已安装的模组文件被修改过。请先备份并恢复原文件。");
        }
        "launch.game_running" => return Some("检测到 SimCity 正在运行，请退出游戏后重试。"),
        "launch.process_identity_unknown" => {
            return Some("未能确认当前游戏是否已退出。请稍后重试，或在通知详情中查看程序名。");
        }
        "launch.scan_failed" => return Some("暂时无法读取游戏状态，请稍后再试。"),
        "launch.invalid_executable" => return Some("未找到游戏主程序，请检查游戏安装文件夹。"),
        "launch.invalid_installation" => return Some("请在「游戏设置」里重新选择游戏安装文件夹。"),
        "Mod 文件已被修改，无法安全卸载" => {
            return Some("模组文件已被修改。请先备份，再恢复原文件后卸载。");
        }
        "未找到该原生 package 记录" => return Some("找不到安装记录，请重新扫描模组。"),
        _ => {}
    }
    if first.starts_with("game_incompatible:") || first.starts_with("game-incompatible:") {
        return Some(match first.split(':').nth(1).map(str::trim) {
            Some("unknown_build") => {
                "这个模组要求指定的游戏版本。未能识别当前版本，请检查游戏安装文件夹。"
            }
            Some("build") => "这个模组不支持当前游戏版本，请选择匹配的模组版本。",
            Some("product") => "没有找到模组所需的资料片，请检查是否已安装。",
            Some("platform") => "这个模组不支持当前游戏平台。",
            _ => "模组与当前游戏不兼容，请核对游戏版本和所需资料片。",
        });
    }
    if first.starts_with("游戏刚打开就异常退出") {
        return Some("游戏刚打开就退出了，请用原来的快捷方式试一次。");
    }
    if first.contains("os error 5)") || first.contains("Permission denied") {
        return Some("没有权限打开文件，请检查文件夹权限。");
    }
    if first.contains("os error 32)") || first.contains("os error 33)") {
        return Some("文件正被占用，请关闭使用它的程序后重试。");
    }
    if first.contains("os error 2)") || first.contains("os error 3)") {
        return Some("找不到文件，请检查文件位置后重试。");
    }
    if first.contains("os error 112)") {
        return Some("磁盘空间不足，请清理空间后重试。");
    }
    Some(match first {
        "dependency_unsatisfiable" => "缺少配套模组或版本不匹配，请检查模组要求。",
        "archive_changed" | "Cached archive changed" => "模组文件已变化，请重新导入。",
        "Invalid SimCityData directory" => "请在「游戏设置」里重新选择游戏安装文件夹。",
        "registry_changed" | "invalid_lock" => "模组安装记录已变化，请重新扫描。",
        "Another content operation is in progress" => "正在更新游戏文件，请稍后再试。",
        "上次安装被中断，请重试" => "上次安装中断了，请重新安装。",
        _ => return None,
    })
}

// Exact match only. Never display an unrecognized prefix, even on success.
pub(super) fn guidance(text: &str) -> Option<&'static str> {
    const GUIDANCE: &[&str] = &[
        "找不到游戏安装文件夹。请检查硬盘是否已连接，再点「浏览」重新选择。",
        "选得太深了。请返回上一层，选中能看到 SimCityData 的文件夹。",
        "这里没有 SimCityData。请打开游戏安装文件夹，看到 SimCityData 后直接点「选择文件夹」。",
        "找到了 SimCityData，但缺少 SimCity.exe。请检查是否选对了游戏安装文件夹，或修复游戏后重试。",
        "请给游戏起个名字，最多 80 个字。",
        "无法打开游戏安装文件夹，请检查读取权限。",
        "请点「浏览」选择存档文件夹，通常是「文档」里的 SimCity 下的 Games。",
        "存档位置选成了游戏文件夹。请改选「文档」里的 SimCity 下的 Games，或选择你存放城市的文件夹。",
        "这个游戏已经添加过了，请在左侧选择它。",
        "在列表里找不到这个游戏",
        "图片不能超过 16 MB",
        "请选择 PNG、JPEG 或 WebP 图片",
        "无法读取图片",
        "图片尺寸过大，请选择不超过 1600 万像素的图片",
        "当前游戏已改变，请重新打开播放集编辑器",
        "请先在左侧选择游戏",
        "播放集不存在，请重新扫描",
        "播放集名称需要 1–80 个字符，且不能包含换行",
        "播放集名称已存在，请换一个名称",
        "播放集数量已达上限（128 个）",
        "播放集成员重复",
        "部分模组已移除，请重新打开编辑器",
        "模组版本已改变，请重新打开编辑器",
        "已取消 Windows 授权。要启动游戏，请重试并确认授权。",
        "正在更新游戏文件，请稍后再试。",
        "请先添加游戏",
        "游戏文件已变化，请在首页点「重新扫描」后再启动。",
        "大地图启动文件缺失或已被替换。请在「诊断」中查看大地图兼容性，修复后再启动。",
        "无法唯一定位城市存档，请刷新存档列表。",
        "请稍后重试",
        "请在任务栏中切换到游戏窗口。",
        "请重新选择当前游戏中的模组再安装。",
        "请重新选择当前游戏中的模组。",
        "这座城市需要的地图程序缺失或无法通过检查。请重新安装这张地图的 SCMOD 文件。",
        "正在等待游戏打开，请留意 Windows 或 EA 的提示。",
        "请先检查游戏是否已在运行，再点首页的「重新扫描」。",
    ];
    GUIDANCE.iter().copied().find(|&line| line == text)
}

pub(super) fn summarize(level: ToastLevel, title: &str, data: &str) -> Notice {
    let (heading, hint) = match title {
        "设置未能保存，请重试" => ("设置未能保存，请重试", "请检查文件夹是否可以读写。"),
        "SCMOD 安装失败" | "无法安装原生 package" => {
            ("模组安装失败", "请查看通知详情，确认安装失败的原因。")
        }
        "SCMOD 导入失败" => ("模组导入失败", "请重新下载模组文件后再导入。"),
        "仅支持 .scmod 和 .package" => ("无法导入这个文件", "请选择 .scmod 或 .package 文件。"),
        "目标文件夹不合适" => ("请选择其他文件夹", "请选择游戏安装文件夹里的模组位置。"),
        "安装目标已改变" => ("已切换游戏", "请重新选择要安装的模组。"),
        "无需重复安装" => ("无需重复安装", "这个模组已经安装。"),
        "原生 package 已安装，但兼容性未知" => {
            ("模组已安装", "无法确认兼容性，建议先备份存档。")
        }
        "SCMOD 导入成功" => ("模组已导入", "在「我的内容」中选择模组即可安装。"),
        "SCMOD 安装成功" => ("模组已安装", "下次启动游戏时生效。"),
        "SCMOD 更新成功" => ("模组已更新", "下次启动游戏时生效。"),
        "SCMOD 已是当前修订" => ("无需更新", "已安装的版本和导入的版本相同。"),
        "正在安装 SCMOD" => ("正在安装模组", "正在检查游戏文件，请稍候。"),
        "正在校验…" => ("正在检查文件", "请稍后重试"),
        "卸载失败" => ("模组卸载失败", "请重新扫描模组后再试。"),
        "Mod 已卸载" => ("模组已卸载", "需要时可以重新安装。"),
        "内容已移除" => ("内容已移除", "需要时可以重新导入。"),
        "选择图片失败" => ("选择图片失败", "请换一张图片重试。"),
        "保存播放集失败" => ("保存播放集失败", "请检查名称和所选模组后重试。"),
        "删除播放集失败" => ("删除播放集失败", "请刷新播放集后重试。"),
        "播放集已保存，游戏文件未改变" => ("播放集已保存", "游戏文件没有改变。"),
        "播放集配方已删除，文件已保留" => ("播放集已删除", "模组文件已保留。"),
        "已同步 .scp" => ("模组列表已更新", "可以查看当前游戏的模组了。"),
        "无法同步 .scp" | "写入 .scp 失败" => {
            ("模组列表更新失败", "请检查游戏文件夹是否可以读写。")
        }
        "Tray unavailable" => ("无法最小化到托盘", "可以继续使用启动器。"),
        "启动游戏失败" => (
            "启动游戏失败",
            "请检查游戏安装文件夹，或用原来的快捷方式试一次。",
        ),
        "正在启动游戏" | "游戏进程已启动" => {
            ("正在启动游戏", "请留意任务栏里的授权或登录提示。")
        }
        "游戏已在运行" => ("游戏已在运行", "请在任务栏中切换到游戏窗口。"),
        "游戏已成功退出" => ("游戏已退出", "现在可以管理模组了。"),
        "无法确认游戏是否打开" | "暂时无法检查游戏状态" => {
            ("无法确认游戏是否打开", "请先在任务栏查看游戏是否正在运行。")
        }
        "等了 3 分钟，仍未找到游戏" => ("游戏启动超时", "请用原来的快捷方式试一次。"),
        "还没看到游戏打开" | "尚未检测到游戏启动" => {
            ("仍在等待游戏打开", "请留意任务栏里的授权或登录提示。")
        }
        "系统消息" if data == "已取消安装" || data == tr("已取消安装") => {
            ("已取消安装", "没有安装新的模组。")
        }
        "系统消息" if data.starts_with("扫描完成") => {
            ("扫描完成", "游戏和存档列表已刷新。")
        }
        "系统消息" if data.starts_with("已打开") || data.starts_with("Opened ") => {
            ("已打开文件夹", "请在文件资源管理器中查看。")
        }
        _ => match level {
            ToastLevel::Error => ("操作未完成", "请稍后重试。如果仍然失败，请查看详细信息。"),
            ToastLevel::Warning => ("需要留意", "请查看详细信息后再继续。"),
            ToastLevel::Success => ("操作已完成", "可在通知中心查看记录。"),
            ToastLevel::Info => ("系统消息", "有一条新的操作记录。"),
        },
    };
    let known = guidance(data);
    let simple = matches!(
        data,
        "正在校验归档、依赖与安装目标，请稍候。"
            | "已取消安装"
            | "播放集已保存，游戏文件未改变"
            | "播放集配方已删除，文件已保留"
    ) || data == tr("已取消安装")
        || data == tr("播放集已保存，游戏文件未改变")
        || data == tr("播放集配方已删除，文件已保留");
    let description = if level == ToastLevel::Success {
        hint
    } else {
        known.or_else(|| reason(data)).unwrap_or(hint)
    };
    Notice {
        title: i18n::message(heading),
        description: i18n::message(description),
        has_details: !simple
            && !data.trim().is_empty()
            && known.is_none()
            && data != hint
            && data != heading,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_untrusted_text_on_compact_surfaces() {
        for locale in ["zh-CN", "en-US"] {
            i18n::set_locale(locale);
            for level in [
                ToastLevel::Error,
                ToastLevel::Warning,
                ToastLevel::Info,
                ToastLevel::Success,
            ] {
                for title in ["SCMOD 安装失败", "系统消息", "StackTraceSecret"] {
                    for data in [
                        "StackTraceSecret",
                        "请先添加游戏\nStackTraceSecret",
                        r#"{"data":"StackTraceSecret"}"#,
                        r"D:\StackTraceSecret\a.exe",
                    ] {
                        let summary = summarize(level, title, data);
                        assert!(summary.has_details);
                        for line in [&summary.title, &summary.description] {
                            assert!(
                                !line.is_empty()
                                    && !line.contains("StackTraceSecret")
                                    && !line.contains('\n')
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn uninstall_only_reports_a_running_game_on_positive_detection() {
        for (locale, running) in [("zh-CN", "正在运行"), ("en-US", "is running")] {
            i18n::set_locale(locale);
            for code in [
                "launch.game_running",
                "launch.process_identity_unknown",
                "launch.scan_failed",
                "Mod 文件已被修改，无法安全卸载",
                "other",
            ] {
                let data = format!("{code}: diagnostic");
                let notice = summarize(ToastLevel::Error, "卸载失败", &data);
                assert_eq!(
                    notice.description.contains(running),
                    code == "launch.game_running"
                );
                assert!(!notice.description.contains("diagnostic"));
                assert!(notice.has_details);
            }
        }
    }
    #[test]
    fn graphics_conflicts_keep_diagnostics_out_of_summary() {
        for (locale, conflict, backup) in [
            ("zh-CN", "画面插件", "备份"),
            ("en-US", "plug-in", "backup"),
        ] {
            i18n::set_locale(locale);
            for (code, key) in [
                (
                    "Unrecognized SimCity/d3d9.dll (SHA-256 secret). File preserved.",
                    conflict,
                ),
                ("graphics_backup_invalid", backup),
            ] {
                let notice = summarize(
                    ToastLevel::Error,
                    "SCMOD 安装失败",
                    &format!("{code}\nD:\\secret"),
                );
                assert!(notice.description.contains(key), "{}", notice.description);
                assert!(!notice.description.contains("secret"));
                assert!(notice.has_details);
            }
        }
    }
    #[test]
    fn incompatible_mod_keeps_data_out_of_summary() {
        for (locale, expected) in [("zh-CN", "不兼容"), ("en-US", "incompatible")] {
            i18n::set_locale(locale);
            for code in ["game_incompatible", "game-incompatible"] {
                let data =
                    format!("{code}: org.openscp.project.12\nMod · 拉斯维加斯\nD:\\dawn\\data");
                let summary = summarize(ToastLevel::Error, "SCMOD 安装失败", &data);
                assert!(summary.description.contains(expected));
                assert!(!summary.description.contains("org.openscp"));
                assert!(summary.has_details);
            }
        }
    }
    #[test]
    fn simple_guidance_has_no_disclosure() {
        i18n::set_locale("zh-CN");
        let summary = summarize(ToastLevel::Error, "启动游戏失败", "请先添加游戏");
        assert_eq!(summary.description, "请先添加游戏");
        assert!(!summary.has_details);
        assert!(!summarize(ToastLevel::Error, "SCMOD 安装失败", "").has_details);
    }
    #[test]
    fn map_category_and_manifest_share_one_tag() {
        assert_eq!(
            mod_tags(
                &[Category::Maps, Category::Mods],
                &["map".into(), "map".into()]
            ),
            vec!["地图"]
        );
    }
}
