//! Production Rust literals, including runtime messages and format templates.
use super::*;
use syn::visit::Visit;
struct Audit {
    missing: std::collections::BTreeSet<String>,
}
fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && matches!(&a.meta,syn::Meta::List(list) if list.tokens.to_string().contains("test"))
    })
}
fn normalize(value: &str) -> String {
    let mut output = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' && chars.peek() != Some(&'{') {
            for c in chars.by_ref() {
                if c == '}' {
                    break;
                }
            }
            output.push_str("AUDIT_VALUE");
        } else {
            output.push(c);
        }
    }
    output
}
impl Audit {
    fn tokens(&mut self, stream: proc_macro2::TokenStream) {
        for token in stream {
            match token {
                proc_macro2::TokenTree::Group(group) => self.tokens(group.stream()),
                proc_macro2::TokenTree::Literal(literal) => {
                    if let Ok(value) = syn::parse_str::<syn::LitStr>(&literal.to_string()) {
                        self.visit_lit_str(&value);
                    }
                }
                _ => {}
            }
        }
    }
}
impl<'ast> Visit<'ast> for Audit {
    fn visit_macro(&mut self, item: &'ast syn::Macro) {
        self.tokens(item.tokens.clone());
    }
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if !is_test(&item.attrs) {
            syn::visit::visit_item_mod(self, item);
        }
    }
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if !is_test(&item.attrs) {
            syn::visit::visit_item_fn(self, item);
        }
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if call.method == "child" {
            if let Some(syn::Expr::Lit(value)) = call.args.first() {
                if let syn::Lit::Str(text) = &value.lit {
                    let text = text.value();
                    if text.chars().any(|c| ('一'..='鿿').contains(&c)) && text != "简体中文"
                    {
                        self.missing
                            .insert(format!("Unlocalized child literal: {text}"));
                    }
                }
            }
        }
        syn::visit::visit_expr_method_call(self, call);
    }
    fn visit_lit_str(&mut self, literal: &'ast syn::LitStr) {
        let value = literal.value();
        if !value.chars().any(|c| ('一'..='鿿').contains(&c)) {
            return;
        }
        // Native language names and internal prefix used to select diagnostic banners.
        if matches!(
            value.as_str(),
            "简体中文" | "中 / EN" | "中文 / EN" | "存档身份"
        ) {
            return;
        }
        let sample = normalize(&value);
        if message(&sample) == sample {
            self.missing.insert(value);
        }
    }
}
fn scan(path: &std::path::Path, audit: &mut Audit) {
    for entry in std::fs::read_dir(path).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "i18n") {
                continue;
            }
            scan(&path, audit);
        } else if path.extension().is_some_and(|e| e == "rs")
            && !matches!(
                path.file_name().and_then(|n| n.to_str()),
                Some("i18n.rs" | "tests.rs")
            )
        {
            let source = std::fs::read_to_string(&path).unwrap();
            let file = syn::parse_file(&source).unwrap();
            audit.visit_file(&file);
        }
    }
}
#[test]
fn all_production_launcher_literals_and_templates_have_english() {
    set_locale("en-US");
    let mut audit = Audit {
        missing: Default::default(),
    };
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    for name in [
        "dawn-app",
        "dawn-ui",
        "dawn-platform",
        "dawn-store",
        "dawn-sdk",
        "dawn-domain",
        "dawn-theme",
    ] {
        scan(&crates.join(name).join("src"), &mut audit);
    }
    assert!(
        audit.missing.is_empty(),
        "Missing English messages/templates:\n{:#?}",
        audit.missing
    );
}
#[test]
fn scan_toast_and_custom_chinese_names_do_not_leak_or_get_rewritten() {
    set_locale("en-US");
    assert_eq!(
        message("扫描完成 · 2 个区域存档 · 6 个未登记包"),
        "Scan complete · 2 region saves · 6 unmanaged packages"
    );
    assert_eq!(
        message("扫描完成 · 2 个区域存档 · 6 个未登记包 · 1 个警告"),
        "Scan complete · 2 region saves · 6 unmanaged packages · 1 warnings"
    );
    assert_eq!(
        message("同名记录不是 SCMOD，无法更新\n我的中文模组 · 我的实例"),
        "The existing record is not an SCMOD; unable to update\n我的中文模组 · 我的实例"
    );
    assert_eq!(
        message("Mod 已卸载 · 我的测试模组"),
        "Mod uninstalled · 我的测试模组"
    );
    assert_eq!(
        message("文件已备份到 D:/我的存档/原版体验.package"),
        "Files backed up to D:/我的存档/原版体验.package"
    );
}
