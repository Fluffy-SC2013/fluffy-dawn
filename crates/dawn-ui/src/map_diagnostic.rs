use super::*;
use dawn_app::MapCheck;

impl DawnAppView {
    pub(super) fn ensure_map_scan(&mut self, cx: &mut Context<Self>) {
        let root = self.state.game().map(|g| g.root.clone());
        let generation = self.page_generation;
        if self
            .map_scan
            .as_ref()
            .is_some_and(|(n, r, _)| *n == generation && *r == root)
        {
            return;
        }
        self.map_scan = Some((generation, root.clone(), None));
        let snapshot = self.state.clone();
        let task = cx
            .background_executor()
            .spawn(async move { snapshot.map_diagnostic() });
        cx.spawn(async move |this, cx| {
            let check = task.await;
            let _ = this.update(cx, |this, cx| {
                if let Some((n, r, result)) = &mut this.map_scan
                    && generation == *n
                    && root == *r
                {
                    *result = Some(check);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn map_card(&self, cx: &mut Context<Self>) -> (Div, DiagnosticLevel) {
        let theme = &self.state.theme;
        let t = theme.tokens;
        let result = self.map_scan.as_ref().and_then(|s| s.2);
        let (level, title, detail) = copy(result);
        let color = match level {
            DiagnosticLevel::Ok => t.success,
            DiagnosticLevel::Warn => t.warning,
            DiagnosticLevel::Error => t.danger,
            _ => t.info,
        };
        let mut header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(tk::space::SM))
            .child(section_title(theme, tr("大地图兼容性 · 8 km")));
        if result.is_some() {
            header = header.child(
                secondary_button(theme, tr("重新检测"))
                    .id("check-large-map")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.map_scan = None;
                        cx.notify();
                    })),
            );
        }
        (
            card(theme)
                .gap(px(tk::space::MD))
                .child(header)
                .child(diagnostic_row(theme, color, title, detail)),
            level,
        )
    }
}

fn copy(result: Option<MapCheck>) -> (DiagnosticLevel, &'static str, &'static str) {
    use DiagnosticLevel::{Error, Info, Ok, Warn};
    use MapCheck::*;
    match result {
        None => (
            Info,
            tr("正在检查"),
            tr("正在读取当前游戏的启动文件和地图。"),
        ),
        Some(SelectGame) => (
            Info,
            tr("请先选择游戏"),
            tr("在左侧添加或选择一份游戏，再检查能否安装大地图。"),
        ),
        Some(Layout) => (
            Error,
            tr("暂不建议安装"),
            tr(
                "未找到与大地图匹配的游戏启动目录。请在游戏设置中重新选择包含 SimCityData 的安装文件夹。",
            ),
        ),
        Some(Unknown) => (
            Warn,
            tr("暂时无法判断"),
            tr("无法确认游戏版本或读取相关文件。请关闭游戏，检查所选安装目录后重新检测。"),
        ),
        Some(Ready) => (
            Ok,
            tr("可以尝试安装"),
            tr(
                "未发现图形插件占用大地图入口。请在「模组」中导入大地图，安装时还会检查地图要求和游戏版本。",
            ),
        ),
        Some(Plugin) => (
            Warn,
            tr("安装前需要选择"),
            tr(
                "已有文件占用 d3d9.dll，可能来自图形插件。安装时可取消，或备份后替换。替换会停用原插件，保留原文件可能导致地图只显示中央 2 km。",
            ),
        ),
        Some(Missing) => (
            Error,
            tr("缺少大地图启动文件"),
            tr("请关闭游戏，在「模组」中重新安装大地图，完成后重新检测。"),
        ),
        Some(Changed) => (
            Error,
            tr("大地图入口已变化"),
            tr(
                "图形插件可能替换了 d3d9.dll，地图可能只显示中央 2 km。请关闭游戏，在「模组」中重新安装大地图，遇到冲突时先备份再替换。",
            ),
        ),
        Some(Config) => (
            Error,
            tr("大地图配置缺失或损坏"),
            tr("请在「模组」中重新安装大地图以恢复配置。"),
        ),
        Some(NoMaps) => (
            Warn,
            tr("没有可识别的大地图"),
            tr("请检查当前播放集是否启用了大地图，必要时在「模组」中重新安装。"),
        ),
        Some(Unverified | Stale) => (
            Info,
            tr("已安装，等待启动验证"),
            tr("请启动游戏，停在主菜单，再回到这里重新检测。当前文件尚无可用的启动记录。"),
        ),
        Some(Active) => (
            Ok,
            tr("最近一次记录显示已生效"),
            tr("启动记录显示大地图程序已加载并识别到地图。进入城市前，请确认预览覆盖完整地图。"),
        ),
        Some(Inactive) => (
            Error,
            tr("上次启动未确认生效"),
            tr(
                "请先不要进入城市或保存。退出游戏，检查图形插件和地图是否启用，然后重新安装大地图。",
            ),
        ),
        Some(Fallback) => (
            Warn,
            tr("大地图已加载，图形插件未加载"),
            tr("上次启动使用了系统图形接口。请检查插件是否支持 32 位游戏。"),
        ),
    }
}

#[test]
fn map_diagnostic_switches_language_for_all_results() {
    use MapCheck::*;
    for result in [
        SelectGame, Layout, Unknown, Ready, Plugin, Missing, Changed, Config, NoMaps, Unverified,
        Active, Inactive, Stale, Fallback,
    ] {
        i18n::set_locale("zh-CN");
        let (level, zh, detail) = copy(Some(result));
        i18n::set_locale("en-US");
        let (other, en, body) = copy(Some(result));
        i18n::set_locale("zh-CN");
        assert_eq!(level, other);
        assert_ne!(zh, en);
        assert_ne!(detail, body);
        assert!(en.is_ascii() && body.is_ascii());
    }
}
