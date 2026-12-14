//! Pure AST registry import canonicalization and dependency identifier extraction.

use std::collections::BTreeSet;
use std::ops::Range;

use anyhow::{Context, Result, bail};
use proc_macro2::{TokenStream, TokenTree};
use syn::visit::{self, Visit};
use syn::{ExprPath, ItemUse, Macro, Path as SynPath, TypePath, UseTree};

use crate::cfg_strip::{has_cfg_test_attr, impl_item_attrs, item_attrs};

/// Result of canonicalizing internal registry imports and collecting referenced dependency
/// identifiers from non-test Rust code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedRustSource {
    pub rewritten_source: String,
    pub registry_dependencies: Vec<String>,
    /// Sorted, deduplicated external Rust crate identifiers referenced in non-test items
    /// (excluding built-in roots `crate`/`self`/`super`/`std`/`core`/`alloc`/`dioxus`).
    pub external_crate_idents: Vec<String>,
}

const IGNORED_EXTERNAL_ROOTS: &[&str] = &[
    "crate",
    "self",
    "super",
    "std",
    "core",
    "alloc",
    "dioxus",
];

/// Returns `true` for root path identifiers that are never emitted as external Cargo deps.
pub fn is_ignored_external_root(ident: &str) -> bool {
    IGNORED_EXTERNAL_ROOTS.contains(&ident)
}

fn kebab_case(ident: &str) -> String {
    ident.replace('_', "-")
}

/// Rewrites internal registry imports (`crate::utils` -> `crate::lib::utils`,
/// `crate::ui` -> `crate::components::ui`, `crate::icons` -> `crate::components::icons`,
/// preserving `crate::hooks` and `crate::lib`) losslessly via byte-range splicing.
///
/// Skips `#[cfg(test)]` items during traversal.
pub fn rewrite_registry_imports(source: &str) -> Result<String> {
    Ok(extract_and_rewrite_rust_source(source, "")?.rewritten_source)
}

/// Parses a Rust source file with `syn`, rewrites internal registry imports to canonical
/// consumer alias paths losslessly via byte-range splicing, and extracts sorted,
/// deduplicated `registry_dependencies` and `external_crate_idents` while skipping
/// `#[cfg(test)]` items.
pub fn extract_and_rewrite_rust_source(
    source: &str,
    self_item_name: &str,
) -> Result<ExtractedRustSource> {
    let file = syn::parse_file(source).context("failed to parse Rust source with syn")?;

    let mut collector = DepCollector {
        edits: Vec::new(),
        registry_dependencies: BTreeSet::new(),
        external_crate_idents: BTreeSet::new(),
    };
    collector.visit_file(&file);

    let rewritten_source = apply_byte_edits(source, collector.edits)?;

    let registry_dependencies = collector
        .registry_dependencies
        .into_iter()
        .filter(|dep| dep != self_item_name)
        .collect();
    let external_crate_idents = collector.external_crate_idents.into_iter().collect();

    Ok(ExtractedRustSource {
        rewritten_source,
        registry_dependencies,
        external_crate_idents,
    })
}

struct DepCollector {
    edits: Vec<(Range<usize>, String)>,
    registry_dependencies: BTreeSet<String>,
    external_crate_idents: BTreeSet<String>,
}

impl DepCollector {
    fn record_external_root(&mut self, ident: &str) {
        if is_ignored_external_root(ident) {
            return;
        }
        self.external_crate_idents.insert(ident.to_string());
    }

    fn collect_use_tree_root(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(use_path) => {
                let root = use_path.ident.to_string();
                if root == "crate" {
                    self.collect_crate_subtree(&use_path.tree);
                } else {
                    self.record_external_root(&root);
                }
            }
            UseTree::Name(use_name) => {
                self.record_external_root(&use_name.ident.to_string());
            }
            UseTree::Rename(use_rename) => {
                self.record_external_root(&use_rename.ident.to_string());
            }
            UseTree::Group(use_group) => {
                for item in &use_group.items {
                    self.collect_use_tree_root(item);
                }
            }
            UseTree::Glob(_) => {}
        }
    }

    fn collect_crate_subtree(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                let seg = p.ident.to_string();
                match seg.as_str() {
                    "utils" => {
                        self.edits
                            .push((p.ident.span().byte_range(), "lib::utils".to_string()));
                        self.registry_dependencies.insert("utils".to_string());
                    }
                    "icons" => {
                        self.edits
                            .push((p.ident.span().byte_range(), "components::icons".to_string()));
                        self.registry_dependencies.insert("icons".to_string());
                    }
                    "ui" => {
                        self.edits
                            .push((p.ident.span().byte_range(), "components::ui".to_string()));
                        self.collect_module_idents(&p.tree);
                    }
                    "hooks" => {
                        self.collect_module_idents(&p.tree);
                    }
                    "lib" => {
                        // Keep `crate::lib::<mod>` as-is.
                    }
                    _ => {}
                }
            }
            UseTree::Name(n) => {
                let seg = n.ident.to_string();
                match seg.as_str() {
                    "utils" => {
                        self.edits
                            .push((n.ident.span().byte_range(), "lib::utils".to_string()));
                        self.registry_dependencies.insert("utils".to_string());
                    }
                    "icons" => {
                        self.edits
                            .push((n.ident.span().byte_range(), "components::icons".to_string()));
                        self.registry_dependencies.insert("icons".to_string());
                    }
                    _ => {}
                }
            }
            UseTree::Rename(r) => {
                let seg = r.ident.to_string();
                match seg.as_str() {
                    "utils" => {
                        self.edits
                            .push((r.ident.span().byte_range(), "lib::utils".to_string()));
                        self.registry_dependencies.insert("utils".to_string());
                    }
                    "icons" => {
                        self.edits
                            .push((r.ident.span().byte_range(), "components::icons".to_string()));
                        self.registry_dependencies.insert("icons".to_string());
                    }
                    _ => {}
                }
            }
            UseTree::Group(g) => {
                for item in &g.items {
                    self.collect_crate_subtree(item);
                }
            }
            UseTree::Glob(_) => {}
        }
    }

    fn collect_module_idents(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                self.registry_dependencies
                    .insert(kebab_case(&p.ident.to_string()));
            }
            UseTree::Name(n) => {
                self.registry_dependencies
                    .insert(kebab_case(&n.ident.to_string()));
            }
            UseTree::Rename(r) => {
                self.registry_dependencies
                    .insert(kebab_case(&r.ident.to_string()));
            }
            UseTree::Group(g) => {
                for item in &g.items {
                    self.collect_module_idents(item);
                }
            }
            UseTree::Glob(_) => {}
        }
    }

    fn collect_syn_path(&mut self, path: &SynPath) {
        if path.segments.len() < 2 {
            return;
        }
        let first = path.segments[0].ident.to_string();
        if first == "crate" {
            let second_ident = &path.segments[1].ident;
            let second = second_ident.to_string();
            match second.as_str() {
                "utils" => {
                    self.edits
                        .push((second_ident.span().byte_range(), "lib::utils".to_string()));
                    self.registry_dependencies.insert("utils".to_string());
                }
                "icons" => {
                    self.edits.push((
                        second_ident.span().byte_range(),
                        "components::icons".to_string(),
                    ));
                    self.registry_dependencies.insert("icons".to_string());
                }
                "ui" => {
                    self.edits.push((
                        second_ident.span().byte_range(),
                        "components::ui".to_string(),
                    ));
                    if let Some(third) = path.segments.get(2) {
                        self.registry_dependencies
                            .insert(kebab_case(&third.ident.to_string()));
                    }
                }
                "hooks" => {
                    if let Some(third) = path.segments.get(2) {
                        self.registry_dependencies
                            .insert(kebab_case(&third.ident.to_string()));
                    }
                }
                "lib" => {
                    // Keep `crate::lib::<mod>` as-is.
                }
                _ => {}
            }
        } else {
            self.record_external_root(&first);
        }
    }

    fn scan_token_stream(&mut self, stream: TokenStream) {
        let tokens: Vec<TokenTree> = stream.into_iter().collect();
        let mut i = 0;
        while i < tokens.len() {
            match &tokens[i] {
                TokenTree::Group(group) => {
                    self.scan_token_stream(group.stream());
                    i += 1;
                }
                TokenTree::Ident(first_ident) => {
                    let preceded_by_dot = i > 0
                        && matches!(&tokens[i - 1], TokenTree::Punct(p) if p.as_char() == '.');
                    let preceded_by_colon = i > 0
                        && matches!(&tokens[i - 1], TokenTree::Punct(p) if p.as_char() == ':');

                    if !preceded_by_dot && !preceded_by_colon {
                        let mut chain = vec![first_ident.clone()];
                        let mut cursor = i + 1;
                        while cursor + 2 < tokens.len() {
                            let is_double_colon = matches!(
                                (&tokens[cursor], &tokens[cursor + 1]),
                                (TokenTree::Punct(p1), TokenTree::Punct(p2))
                                    if p1.as_char() == ':' && p2.as_char() == ':'
                            );
                            if is_double_colon
                                && let TokenTree::Ident(next_ident) = &tokens[cursor + 2]
                            {
                                chain.push(next_ident.clone());
                                cursor += 3;
                                continue;
                            }
                            break;
                        }

                        if chain.len() >= 2 {
                            let root = chain[0].to_string();
                            if root == "crate" {
                                let second = chain[1].to_string();
                                match second.as_str() {
                                    "utils" => {
                                        self.edits.push((
                                            chain[1].span().byte_range(),
                                            "lib::utils".to_string(),
                                        ));
                                        self.registry_dependencies.insert("utils".to_string());
                                    }
                                    "icons" => {
                                        self.edits.push((
                                            chain[1].span().byte_range(),
                                            "components::icons".to_string(),
                                        ));
                                        self.registry_dependencies.insert("icons".to_string());
                                    }
                                    "ui" => {
                                        self.edits.push((
                                            chain[1].span().byte_range(),
                                            "components::ui".to_string(),
                                        ));
                                        if let Some(third) = chain.get(2) {
                                            self.registry_dependencies
                                                .insert(kebab_case(&third.to_string()));
                                        }
                                    }
                                    "hooks" => {
                                        if let Some(third) = chain.get(2) {
                                            self.registry_dependencies
                                                .insert(kebab_case(&third.to_string()));
                                        }
                                    }
                                    "lib" => {}
                                    _ => {}
                                }
                            } else {
                                self.record_external_root(&root);
                            }
                            i = cursor;
                            continue;
                        }
                    }
                    i += 1;
                }
                _ => {
                    i += 1;
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for DepCollector {
    fn visit_item(&mut self, node: &'ast syn::Item) {
        if has_cfg_test_attr(item_attrs(node)) {
            return;
        }
        visit::visit_item(self, node);
    }

    fn visit_impl_item(&mut self, node: &'ast syn::ImplItem) {
        if has_cfg_test_attr(impl_item_attrs(node)) {
            return;
        }
        visit::visit_impl_item(self, node);
    }

    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        self.collect_use_tree_root(&node.tree);
        visit::visit_item_use(self, node);
    }

    fn visit_expr_path(&mut self, node: &'ast ExprPath) {
        if node.qself.is_none() {
            self.collect_syn_path(&node.path);
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_type_path(&mut self, node: &'ast TypePath) {
        if node.qself.is_none() {
            self.collect_syn_path(&node.path);
        }
        visit::visit_type_path(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        self.scan_token_stream(node.tokens.clone());
        visit::visit_macro(self, node);
    }
}

pub(crate) fn apply_byte_edits(
    source: &str,
    mut edits: Vec<(Range<usize>, String)>,
) -> Result<String> {
    if edits.is_empty() {
        return Ok(source.to_string());
    }

    edits.sort_by(|a, b| b.0.start.cmp(&a.0.start).then_with(|| b.0.end.cmp(&a.0.end)));
    edits.dedup();

    let mut prev_start = source.len();
    for (range, _) in &edits {
        if range.start > range.end
            || range.end > source.len()
            || !source.is_char_boundary(range.start)
            || !source.is_char_boundary(range.end)
        {
            bail!(
                "invalid byte edit range {:?} for source of length {}",
                range,
                source.len()
            );
        }
        if range.end > prev_start {
            bail!(
                "overlapping byte edit range {:?} conflicts with subsequent start {}",
                range,
                prev_start
            );
        }
        prev_start = range.start;
    }

    let mut out = source.to_string();
    for (range, replacement) in edits {
        out.replace_range(range, &replacement);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_cfg_test_items_when_collecting_deps() {
        let src = r#"
use crate::utils::cn2;
use crate::ui::button::Button;

pub fn render() -> String {
    cn2("flex", None)
}

#[cfg(test)]
mod tests {
    #[test]
    fn leaks_nothing() {
        let _ = crate::ui::sonner::toast::dismiss(None);
        let _ = crate::ui::slider::Direction::Ltr;
        let _ = crate::ui::date_field::CalendarLocale::EnUs;
        let _ = crate::ui::time_field::CalendarLocale::EnUs;
    }
}
"#;
        let extracted = extract_and_rewrite_rust_source(src, "toast").expect("extract");
        assert_eq!(extracted.registry_dependencies, vec!["button", "utils"]);
        assert!(extracted.rewritten_source.contains("use crate::lib::utils::cn2;"));
        assert!(extracted.rewritten_source.contains("use crate::components::ui::button::Button;"));
    }

    #[test]
    fn real_toast_rs_extracts_zero_leaked_test_dependencies() {
        let toast_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../registry/src/ui/toast.rs");
        let raw = std::fs::read_to_string(&toast_path).expect("read toast.rs");
        let extracted = extract_and_rewrite_rust_source(&raw, "toast").expect("extract toast.rs");

        for forbidden in [
            "date-field",
            "date-range-field",
            "slider",
            "sonner",
            "time-field",
            "time-range-field",
        ] {
            assert!(
                !extracted.registry_dependencies.iter().any(|d| d == forbidden),
                "toast.rs must not leak `{forbidden}` from #[cfg(test)], got: {:?}",
                extracted.registry_dependencies
            );
        }
        assert_eq!(
            extracted.registry_dependencies,
            vec!["button", "icons", "utils"]
        );
    }
}
