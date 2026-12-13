//! Text from players, archives and the OS can contain unbounded tokens.
//! Add break opportunities only at render time, never in stored or copied data.
use gpui::{Div, prelude::*};
use unicode_segmentation::UnicodeSegmentation;

pub(super) trait TextLayoutExt {
    fn wrapped_text(self, text: impl AsRef<str>) -> Div;
}
impl TextLayoutExt for Div {
    fn wrapped_text(self, text: impl AsRef<str>) -> Div {
        self.min_w_0()
            .max_w_full()
            .whitespace_normal()
            .child(soft_wrap(text.as_ref()))
    }
}

/// Fixed-height controls must not acquire a second line.
pub(super) fn single_line(text: String) -> Div {
    gpui::div()
        .min_w_0()
        .max_w_full()
        .truncate()
        .child(text.replace(['\r', '\n'], " "))
}

const BREAK: char = '\u{200b}';

fn soft_wrap(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    let mut count = 0;
    for (offset, cluster) in text.grapheme_indices(true) {
        let punctuation = matches!(cluster, "/" | "\\" | "_" | "-" | ".");
        if punctuation || cluster.trim().is_empty() || cluster == "\u{200b}" {
            append_token(&mut out, &text[start..offset], count);
            out.push_str(cluster);
            if punctuation {
                out.push(BREAK);
            }
            start = offset + cluster.len();
            count = 0;
        } else {
            count += 1;
        }
    }
    append_token(&mut out, &text[start..], count);
    out
}

// Let GPUI choose actual lines at the measured width. Leave short words
// intact and provide extra opportunities inside long IDs and filenames.
fn append_token(out: &mut String, token: &str, count: usize) {
    if count <= 10 {
        out.push_str(token);
        return;
    }
    for (i, cluster) in token.graphemes(true).enumerate() {
        if i > 0 && i % 5 == 0 {
            out.push(BREAK);
        }
        out.push_str(cluster);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_labels_do_not_shrink_or_wrap() {
        let theme = dawn_theme::Theme::default_theme();
        for label in ["市长支持率 · 82", "Mayor rating · 100", "资金 · § 1315513"] {
            let mut badge = crate::chip(&theme, label, 0, 0);
            assert_eq!(badge.style().flex_shrink, Some(0.));
            assert_eq!(
                badge.text_style().white_space,
                Some(gpui::WhiteSpace::Nowrap)
            );
            let mut text = single_line(label.into());
            assert_eq!(
                text.text_style().white_space,
                Some(gpui::WhiteSpace::Nowrap)
            );
        }
    }

    #[test]
    fn paths_ids_and_hashes_remain_complete_with_bounded_runs() {
        let text = format!(
            "game_incompatible: org.openscp.project.{}\r\nMod · 拉斯维加斯\nD:\\dawn\\data\\scmod\\{}\\file.package",
            "W".repeat(64),
            "abc123".repeat(30)
        );
        let display = soft_wrap(&text);
        assert_eq!(display.replace(BREAK, ""), text);
        assert!(
            display
                .split(BREAK)
                .flat_map(str::split_whitespace)
                .all(|s| s.graphemes(true).count() <= 11)
        );
    }
    #[test]
    fn preserves_words_and_grapheme_clusters() {
        let text = "Save game\n城市名称";
        assert_eq!(soft_wrap(text), text);
        for cluster in ["e\u{301}", "👩‍💻", "🇨🇳", "_\u{301}"] {
            let text = cluster.repeat(16);
            assert_eq!(
                soft_wrap(&text).split(BREAK).next().unwrap(),
                cluster.repeat(5)
            );
        }
    }

    // Guard every UI module, including future ones. Runtime messages can
    // contain paths even when the translated heading itself is short.
    #[test]
    fn runtime_messages_use_bounded_layout() {
        use syn::visit::Visit;
        struct Check;
        impl<'ast> Visit<'ast> for Check {
            fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
                if call.method == "child"
                    && let Some(syn::Expr::Call(arg)) = call.args.first()
                    && let syn::Expr::Path(path) = arg.func.as_ref()
                    && let Some(func) = path.path.segments.last()
                {
                    assert!(
                        !matches!(
                            func.ident.to_string().as_str(),
                            "message" | "save_preview_error" | "collection_name"
                        ),
                        "Render {} with wrapped_text instead of child",
                        func.ident
                    );
                }
                syn::visit::visit_expr_method_call(self, call);
            }
        }
        fn scan(dir: &std::path::Path) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    scan(&path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    Check.visit_file(
                        &syn::parse_file(&std::fs::read_to_string(&path).unwrap()).unwrap(),
                    );
                }
            }
        }
        scan(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    }
}
