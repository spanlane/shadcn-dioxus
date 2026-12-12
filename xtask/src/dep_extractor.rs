use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result, bail};
use cargo_metadata::{DependencyKind, MetadataCommand};
use proc_macro2::{TokenStream, TokenTree};
use syn::visit::{self, Visit};
use syn::{ExprPath, ItemUse, Macro, Path as SynPath, TypePath, UseTree};

/// Result of extracting dependencies and canonicalizing imports in a Rust source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedSource {
    pub rewritten_source: String,
    pub registry_dependencies: Vec<String>,
    pub crate_dependencies: Vec<String>,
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

fn is_ignored_external_root(ident: &str) -> bool {
    IGNORED_EXTERNAL_ROOTS.contains(&ident)
}

fn kebab_case(ident: &str) -> String {
    ident.replace('_', "-")
}

/// Loads direct normal Cargo dependencies of `shadcn-dioxus-registry` via `cargo_metadata`.
///
/// Returns a map from normalized Rust crate identifier (e.g. `monoxus`, `tw_merge`)
/// to Cargo dependency spec (`"<pkg_name>@<req>"` or `"<pkg_name>"`).
pub fn load_registry_crate_deps(manifest_path: &Path) -> Result<BTreeMap<String, String>> {
    let metadata = MetadataCommand::new()
        .manifest_path(manifest_path)
        .no_deps()
        .exec()
        .with_context(|| format!("failed to execute cargo metadata for {}", manifest_path.display()))?;

    let canonical_manifest = manifest_path.canonicalize().ok();
    let pkg = metadata
        .packages
        .iter()
        .find(|p| p.name.as_str() == "shadcn-dioxus-registry")
        .or_else(|| {
            canonical_manifest.as_ref().and_then(|target| {
                metadata
                    .packages
                    .iter()
                    .find(|p| p.manifest_path.as_std_path().canonicalize().ok().as_ref() == Some(target))
            })
        })
        .or_else(|| metadata.packages.first())
        .with_context(|| format!("no package found in metadata for {}", manifest_path.display()))?;

    let mut deps = BTreeMap::new();
    for dep in &pkg.dependencies {
        if dep.kind != DependencyKind::Normal {
            continue;
        }
        let rust_ident = dep
            .rename
            .as_deref()
            .unwrap_or(&dep.name)
            .replace('-', "_");
        if is_ignored_external_root(&rust_ident) {
            continue;
        }
        let req_raw = dep.req.to_string();
        let req_clean = req_raw.strip_prefix('^').unwrap_or(&req_raw).trim();
        let spec = if req_clean.is_empty() || req_clean == "*" {
            dep.name.clone()
        } else {
            format!("{}@{}", dep.name, req_clean)
        };
        deps.insert(rust_ident, spec);
    }

    Ok(deps)
}

/// Parses a Rust source file with `syn`, rewrites internal registry imports to canonical
/// consumer alias paths losslessly via byte-range splicing, and extracts sorted,
/// deduplicated `registry_dependencies` and `crate_dependencies`.
pub fn extract_and_rewrite_rust_source(
    source: &str,
    self_item_name: &str,
    registry_crate_deps: &BTreeMap<String, String>,
) -> Result<ExtractedSource> {
    let file = syn::parse_file(source).context("failed to parse Rust source with syn")?;

    let mut collector = DepCollector {
        registry_crate_deps,
        edits: Vec::new(),
        registry_dependencies: BTreeSet::new(),
        crate_dependencies: BTreeSet::new(),
    };
    collector.visit_file(&file);

    let rewritten_source = apply_byte_edits(source, collector.edits)?;

    let registry_dependencies = collector
        .registry_dependencies
        .into_iter()
        .filter(|dep| dep != self_item_name)
        .collect();
    let crate_dependencies = collector.crate_dependencies.into_iter().collect();

    Ok(ExtractedSource {
        rewritten_source,
        registry_dependencies,
        crate_dependencies,
    })
}

struct DepCollector<'a> {
    registry_crate_deps: &'a BTreeMap<String, String>,
    edits: Vec<(Range<usize>, String)>,
    registry_dependencies: BTreeSet<String>,
    crate_dependencies: BTreeSet<String>,
}

impl<'a> DepCollector<'a> {
    fn record_external_root(&mut self, ident: &str) {
        if is_ignored_external_root(ident) {
            return;
        }
        if let Some(spec) = self.registry_crate_deps.get(ident) {
            self.crate_dependencies.insert(spec.clone());
        }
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
                    // Check if preceded by `.` or `::` (then it's not a root path segment).
                    let preceded_by_dot = i > 0
                        && matches!(&tokens[i - 1], TokenTree::Punct(p) if p.as_char() == '.');
                    let preceded_by_colon = i > 0
                        && matches!(&tokens[i - 1], TokenTree::Punct(p) if p.as_char() == ':');

                    if !preceded_by_dot && !preceded_by_colon {
                        // Collect `ident (:: ident)+` chain.
                        let mut chain = vec![first_ident.clone()];
                        let mut cursor = i + 1;
                        while cursor + 2 < tokens.len() {
                            let is_double_colon = matches!(
                                (&tokens[cursor], &tokens[cursor + 1]),
                                (TokenTree::Punct(p1), TokenTree::Punct(p2))
                                    if p1.as_char() == ':' && p2.as_char() == ':'
                            );
                            if is_double_colon {
                                if let TokenTree::Ident(next_ident) = &tokens[cursor + 2] {
                                    chain.push(next_ident.clone());
                                    cursor += 3;
                                    continue;
                                }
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

impl<'ast> Visit<'ast> for DepCollector<'_> {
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

fn apply_byte_edits(source: &str, mut edits: Vec<(Range<usize>, String)>) -> Result<String> {
    if edits.is_empty() {
        return Ok(source.to_string());
    }

    // Sort descending by start offset, then descending by end offset.
    edits.sort_by(|a, b| b.0.start.cmp(&a.0.start).then_with(|| b.0.end.cmp(&a.0.end)));
    edits.dedup();

    // Validate non-overlapping ranges and bounds.
    let mut prev_start = source.len();
    for (range, _) in &edits {
        if range.start > range.end || range.end > source.len() {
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

    fn sample_crate_deps() -> BTreeMap<String, String> {
        BTreeMap::from([
            ("monoxus".to_string(), "monoxus@0.2.3".to_string()),
            ("tw_merge".to_string(), "tw_merge@0.1".to_string()),
        ])
    }

    #[test]
    fn rewrites_imports_paths_and_extracts_dependencies() {
        let src = r#"// Leading comment preserved losslessly.
use dioxus::prelude::*;
use crate::utils::cn2;
use crate::icons::Check;
use crate::ui::button_group::ButtonGroup;
use crate::hooks::use_mobile::use_is_mobile;
use crate::lib::format::fmt_date;

/// Doc comment stays intact.
#[component]
pub fn Demo() -> Element {
    let _mobile = use_is_mobile();
    let _inline = crate::utils::cn(["flex"]);
    let _ty: Option<crate::ui::badge::BadgeVariant> = None;
    rsx! {
        monoxus::Dialog::Root {
            ButtonGroup {
                class: cn2("flex", None),
                Check {}
            }
        }
    }
}
"#;

        let extracted =
            extract_and_rewrite_rust_source(src, "demo", &sample_crate_deps()).expect("extract");

        assert!(extracted.rewritten_source.contains("// Leading comment preserved losslessly."));
        assert!(extracted.rewritten_source.contains("/// Doc comment stays intact."));
        assert!(extracted.rewritten_source.contains("use crate::lib::utils::cn2;"));
        assert!(extracted.rewritten_source.contains("use crate::components::icons::Check;"));
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::components::ui::button_group::ButtonGroup;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::hooks::use_mobile::use_is_mobile;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::lib::format::fmt_date;")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("let _inline = crate::lib::utils::cn([\"flex\"]);")
        );
        assert!(
            extracted
                .rewritten_source
                .contains("Option<crate::components::ui::badge::BadgeVariant>")
        );

        assert_eq!(
            extracted.registry_dependencies,
            vec!["badge", "button-group", "icons", "use-mobile", "utils"]
        );
        assert_eq!(extracted.crate_dependencies, vec!["monoxus@0.2.3"]);
    }

    #[test]
    fn excludes_self_registry_dependency() {
        let src = r#"
use crate::ui::button_group::ButtonGroupItem;
use crate::utils::cn;

pub fn render() -> String {
    cn(["a"])
}
"#;

        let extracted = extract_and_rewrite_rust_source(src, "button-group", &sample_crate_deps())
            .expect("extract");
        assert_eq!(extracted.registry_dependencies, vec!["utils"]);
        assert!(
            extracted
                .rewritten_source
                .contains("use crate::components::ui::button_group::ButtonGroupItem;")
        );
    }

    #[test]
    fn handles_grouped_crate_imports() {
        let src = r#"
use crate::{utils::cn, icons::ChevronDown, ui::{card::Card, dialog::Dialog}};
"#;

        let extracted =
            extract_and_rewrite_rust_source(src, "demo", &sample_crate_deps()).expect("extract");

        assert!(extracted.rewritten_source.contains(
            "use crate::{lib::utils::cn, components::icons::ChevronDown, components::ui::{card::Card, dialog::Dialog}};"
        ));
        assert_eq!(
            extracted.registry_dependencies,
            vec!["card", "dialog", "icons", "utils"]
        );
    }

    #[test]
    fn loads_real_registry_crate_deps_from_cargo_metadata() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join("crates/registry/Cargo.toml");
        let deps = load_registry_crate_deps(&manifest).expect("load registry crate deps");
        assert!(deps.contains_key("monoxus"), "expected monoxus in {deps:?}");
        assert!(deps.contains_key("tw_merge"), "expected tw_merge in {deps:?}");
        assert_eq!(
            deps.get("shadcn_core").map(String::as_str),
            Some("shadcn-core@0.1.0"),
            "expected shadcn-core@0.1.0 in {deps:?}"
        );
        assert!(!deps.contains_key("dioxus"), "dioxus must be excluded");
    }
}
