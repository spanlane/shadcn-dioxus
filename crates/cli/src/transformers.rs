use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::Range;

use anyhow::{Context, Result, bail};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use shadcn_dioxus_schema::{ComponentsJson, MenuColor};
use syn::visit::{self, Visit};
use syn::{ExprPath, ItemUse, Macro, Path as SynPath, TypePath, UseTree};

/// Exact translucent menu utility classes from upstream `transform-menu.ts:6-7`.
pub const TRANSLUCENT_CLASSES: &str = "animate-none! relative bg-popover/70 before:pointer-events-none before:absolute before:inset-0 before:-z-1 before:rounded-[inherit] before:backdrop-blur-2xl before:backdrop-saturate-150 **:data-[slot$=-item]:focus:bg-foreground/10 **:data-[slot$=-item]:data-highlighted:bg-foreground/10 **:data-[slot$=-separator]:bg-foreground/5 **:data-[slot$=-trigger]:focus:bg-foreground/10 **:data-[slot$=-trigger]:aria-expanded:bg-foreground/10! **:data-[variant=destructive]:focus:bg-foreground/10! **:data-[variant=destructive]:text-accent-foreground! **:data-[variant=destructive]:**:text-accent-foreground!";

/// Context passed into the lossless Rust source transformer pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformContext {
    pub config: ComponentsJson,
    pub css_content: String,
}

impl TransformContext {
    pub fn new(config: ComponentsJson, css_content: impl Into<String>) -> Self {
        Self {
            config,
            css_content: css_content.into(),
        }
    }
}

/// Runs the lossless `syn` + `proc-macro2` (`span-locations`) transformation pipeline:
/// 1. `transform_import`
/// 2. `transform_icons` (when source is an `icons.rs` module and `icon_library` is configured)
/// 3. `transform_menu`
/// 4. `transform_font`
/// 5. `cn-rtl-flip` + `transform_cleanup`
/// 6. `transform_rtl` (when `config.rtl == true`)
/// 7. `transform_tw_prefixes` (when `config.tailwind.prefix` is set)
pub fn transform_rust_source(source: &str, ctx: &TransformContext) -> Result<String> {
    let after_imports = transform_imports(source, &ctx.config)?;
    let after_icons = if crate::transform_icons::is_icons_module_source(&after_imports) {
        if let Some(pack) = ctx.config.icon_library.as_deref() {
            if crate::transform_icons::is_supported_icon_library(pack)
                && (pack != "lucide"
                    || crate::transform_icons::detect_icon_library(&after_imports)
                        .is_some_and(|existing| existing != pack))
            {
                crate::transform_icons::transform_icons_module(&after_imports, pack)?
            } else {
                after_imports
            }
        } else {
            after_imports
        }
    } else {
        after_imports
    };
    transform_class_literals(&after_icons, ctx)
}

// ---------------------------------------------------------------------------
// Pass 1: transform_import
// ---------------------------------------------------------------------------

struct AliasTargets {
    utils_subpath: String,
    icons_subpath: String,
    ui_subpath: String,
    hooks_subpath: String,
    lib_subpath: String,
    components_subpath: String,
}

impl AliasTargets {
    fn from_config(config: &ComponentsJson) -> Self {
        let components_subpath = alias_to_crate_subpath(&config.aliases.components);
        let utils_subpath = alias_to_crate_subpath(&config.aliases.utils);
        let icons_subpath = format!("{components_subpath}::icons");
        let ui_subpath = config
            .aliases
            .ui
            .as_deref()
            .map(alias_to_crate_subpath)
            .unwrap_or_else(|| format!("{components_subpath}::ui"));
        let hooks_subpath = config
            .aliases
            .hooks
            .as_deref()
            .map(alias_to_crate_subpath)
            .unwrap_or_else(|| "hooks".to_string());
        let lib_subpath = config
            .aliases
            .lib
            .as_deref()
            .map(alias_to_crate_subpath)
            .unwrap_or_else(|| "lib".to_string());

        Self {
            utils_subpath,
            icons_subpath,
            ui_subpath,
            hooks_subpath,
            lib_subpath,
            components_subpath,
        }
    }

    fn is_all_default(&self) -> bool {
        self.utils_subpath == "lib::utils"
            && self.icons_subpath == "components::icons"
            && self.ui_subpath == "components::ui"
            && self.hooks_subpath == "hooks"
            && self.lib_subpath == "lib"
            && self.components_subpath == "components"
    }
}

fn alias_to_crate_subpath(alias: &str) -> String {
    let trimmed = alias.trim();
    let without_prefix = trimmed
        .strip_prefix("crate::")
        .or_else(|| trimmed.strip_prefix("@/"))
        .or_else(|| trimmed.strip_prefix("~/"))
        .or_else(|| trimmed.strip_prefix("./"))
        .or_else(|| trimmed.strip_prefix('/'))
        .unwrap_or(trimmed);
    let normalized = without_prefix.replace('\\', "/").replace('/', "::");
    normalized
        .split("::")
        .filter(|s| !s.is_empty())
        .map(|s| s.replace('-', "_"))
        .collect::<Vec<_>>()
        .join("::")
}

fn transform_imports(source: &str, config: &ComponentsJson) -> Result<String> {
    let targets = AliasTargets::from_config(config);
    if targets.is_all_default() {
        return Ok(source.to_string());
    }

    let file = syn::parse_file(source).context("failed to parse Rust source for import transform")?;
    let mut visitor = ImportRewriter {
        targets: &targets,
        edits: Vec::new(),
    };
    visitor.visit_file(&file);
    apply_byte_edits(source, visitor.edits)
}

struct ImportRewriter<'a> {
    targets: &'a AliasTargets,
    edits: Vec<(Range<usize>, String)>,
}

impl ImportRewriter<'_> {
    fn push_if_changed(&mut self, range: Range<usize>, canonical: &str, replacement: &str) {
        if replacement != canonical {
            self.edits.push((range, replacement.to_string()));
        }
    }

    fn visit_crate_use_tree(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                let first = p.ident.to_string();
                let first_range = p.ident.span().byte_range();
                match first.as_str() {
                    "lib" => {
                        if let Some((second_range, is_utils)) = match_second_segment(&p.tree, "utils") {
                            if is_utils {
                                self.push_if_changed(
                                    first_range.start..second_range.end,
                                    "lib::utils",
                                    &self.targets.utils_subpath,
                                );
                                return;
                            }
                        }
                        self.push_if_changed(first_range, "lib", &self.targets.lib_subpath);
                    }
                    "components" => {
                        if let Some((second_range, matched)) =
                            match_second_segment_any(&p.tree, &["icons", "ui"])
                        {
                            match matched {
                                "icons" => {
                                    self.push_if_changed(
                                        first_range.start..second_range.end,
                                        "components::icons",
                                        &self.targets.icons_subpath,
                                    );
                                    return;
                                }
                                "ui" => {
                                    self.push_if_changed(
                                        first_range.start..second_range.end,
                                        "components::ui",
                                        &self.targets.ui_subpath,
                                    );
                                    return;
                                }
                                _ => {}
                            }
                        }
                        self.push_if_changed(
                            first_range,
                            "components",
                            &self.targets.components_subpath,
                        );
                    }
                    "hooks" => {
                        self.push_if_changed(first_range, "hooks", &self.targets.hooks_subpath);
                    }
                    _ => {}
                }
            }
            UseTree::Group(g) => {
                for item in &g.items {
                    self.visit_crate_use_tree(item);
                }
            }
            _ => {}
        }
    }

    fn visit_syn_path(&mut self, path: &SynPath) {
        if path.segments.len() < 2 || path.segments[0].ident != "crate" {
            return;
        }
        let seg1 = &path.segments[1].ident;
        let seg1_str = seg1.to_string();
        let seg1_range = seg1.span().byte_range();
        let seg2 = path.segments.get(2).map(|s| &s.ident);

        match (seg1_str.as_str(), seg2) {
            ("lib", Some(s2)) if s2 == "utils" => {
                let r = seg1_range.start..s2.span().byte_range().end;
                self.push_if_changed(r, "lib::utils", &self.targets.utils_subpath);
            }
            ("lib", _) => {
                self.push_if_changed(seg1_range, "lib", &self.targets.lib_subpath);
            }
            ("components", Some(s2)) if s2 == "icons" => {
                let r = seg1_range.start..s2.span().byte_range().end;
                self.push_if_changed(r, "components::icons", &self.targets.icons_subpath);
            }
            ("components", Some(s2)) if s2 == "ui" => {
                let r = seg1_range.start..s2.span().byte_range().end;
                self.push_if_changed(r, "components::ui", &self.targets.ui_subpath);
            }
            ("components", _) => {
                self.push_if_changed(
                    seg1_range,
                    "components",
                    &self.targets.components_subpath,
                );
            }
            ("hooks", _) => {
                self.push_if_changed(seg1_range, "hooks", &self.targets.hooks_subpath);
            }
            _ => {}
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
                TokenTree::Ident(first_ident) if first_ident == "crate" => {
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
                            let s1 = chain[1].to_string();
                            let s1_range = chain[1].span().byte_range();
                            let s2 = chain.get(2);
                            match (s1.as_str(), s2) {
                                ("lib", Some(id2)) if id2 == "utils" => {
                                    let r = s1_range.start..id2.span().byte_range().end;
                                    self.push_if_changed(
                                        r,
                                        "lib::utils",
                                        &self.targets.utils_subpath,
                                    );
                                }
                                ("lib", _) => {
                                    self.push_if_changed(
                                        s1_range,
                                        "lib",
                                        &self.targets.lib_subpath,
                                    );
                                }
                                ("components", Some(id2)) if id2 == "icons" => {
                                    let r = s1_range.start..id2.span().byte_range().end;
                                    self.push_if_changed(
                                        r,
                                        "components::icons",
                                        &self.targets.icons_subpath,
                                    );
                                }
                                ("components", Some(id2)) if id2 == "ui" => {
                                    let r = s1_range.start..id2.span().byte_range().end;
                                    self.push_if_changed(
                                        r,
                                        "components::ui",
                                        &self.targets.ui_subpath,
                                    );
                                }
                                ("components", _) => {
                                    self.push_if_changed(
                                        s1_range,
                                        "components",
                                        &self.targets.components_subpath,
                                    );
                                }
                                ("hooks", _) => {
                                    self.push_if_changed(
                                        s1_range,
                                        "hooks",
                                        &self.targets.hooks_subpath,
                                    );
                                }
                                _ => {}
                            }
                            i = cursor;
                            continue;
                        }
                    }
                    i += 1;
                }
                _ => i += 1,
            }
        }
    }
}

fn match_second_segment(tree: &UseTree, expected: &str) -> Option<(Range<usize>, bool)> {
    match tree {
        UseTree::Path(p) => Some((p.ident.span().byte_range(), p.ident == expected)),
        UseTree::Name(n) => Some((n.ident.span().byte_range(), n.ident == expected)),
        UseTree::Rename(r) => Some((r.ident.span().byte_range(), r.ident == expected)),
        _ => None,
    }
}

fn match_second_segment_any<'a>(
    tree: &UseTree,
    expected: &[&'a str],
) -> Option<(Range<usize>, &'a str)> {
    let ident = match tree {
        UseTree::Path(p) => &p.ident,
        UseTree::Name(n) => &n.ident,
        UseTree::Rename(r) => &r.ident,
        _ => return None,
    };
    for &candidate in expected {
        if ident == candidate {
            return Some((ident.span().byte_range(), candidate));
        }
    }
    None
}

impl<'ast> Visit<'ast> for ImportRewriter<'_> {
    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        if let UseTree::Path(p) = &node.tree {
            if p.ident == "crate" {
                self.visit_crate_use_tree(&p.tree);
            }
        }
        visit::visit_item_use(self, node);
    }

    fn visit_expr_path(&mut self, node: &'ast ExprPath) {
        if node.qself.is_none() {
            self.visit_syn_path(&node.path);
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_type_path(&mut self, node: &'ast TypePath) {
        if node.qself.is_none() {
            self.visit_syn_path(&node.path);
        }
        visit::visit_type_path(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        self.scan_token_stream(node.tokens.clone());
        visit::visit_macro(self, node);
    }
}

// ---------------------------------------------------------------------------
// Passes 2-5: transform_menu -> transform_font -> transform_cleanup -> transform_tw_prefixes
// ---------------------------------------------------------------------------

fn effective_tw_prefix(config: &ComponentsJson) -> Option<&str> {
    config
        .tailwind
        .prefix
        .as_deref()
        .map(|p| p.trim().trim_end_matches(':'))
        .filter(|p| !p.is_empty())
}

/// Applies a Tailwind v4 leading utility prefix (e.g. `tw` -> `tw:hover:bg-primary`, `tw:-mt-4`)
/// to all eligible class tokens while preserving `{expr}` interpolations, variant chains,
/// arbitrary values with colons/parens, `group`/`peer`/`dark`, and already-prefixed tokens.
pub fn apply_tw_prefix(classes: &str, prefix: &str) -> String {
    let prefix = prefix.trim().trim_end_matches(':');
    if prefix.is_empty() || classes.is_empty() {
        return classes.to_string();
    }

    let segments = split_format_segments(classes);
    let mut out = String::with_capacity(classes.len() + 16);
    for seg in segments {
        match seg {
            FormatSegment::Interpolation(expr) => out.push_str(expr),
            FormatSegment::Static(static_part) => {
                out.push_str(&apply_tw_prefix_static(static_part, prefix));
            }
        }
    }
    out
}

fn apply_tw_prefix_static(static_part: &str, prefix: &str) -> String {
    let mut out = String::with_capacity(static_part.len() + 16);
    let bytes = static_part.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ws_start = i;
        while i < bytes.len() {
            let ch = static_part[i..].chars().next().expect("valid char boundary");
            if ch.is_whitespace() {
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        if i > ws_start {
            out.push_str(&static_part[ws_start..i]);
        }

        let tok_start = i;
        while i < bytes.len() {
            let ch = static_part[i..].chars().next().expect("valid char boundary");
            if !ch.is_whitespace() {
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        if i > tok_start {
            let token = &static_part[tok_start..i];
            out.push_str(&prefix_single_token(token, prefix));
        }
    }

    out
}

pub(crate) fn find_last_top_level_colon(token: &str) -> Option<usize> {
    let mut bracket_depth: usize = 0;
    let mut paren_depth: usize = 0;
    let mut last_colon: Option<usize> = None;

    for (idx, b) in token.bytes().enumerate() {
        match b {
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b'(' => paren_depth += 1,
            b')' => paren_depth = paren_depth.saturating_sub(1),
            b':' if bracket_depth == 0 && paren_depth == 0 => {
                last_colon = Some(idx);
            }
            _ => {}
        }
    }

    last_colon
}

fn prefix_single_token(token: &str, prefix: &str) -> String {
    let utility = match find_last_top_level_colon(token) {
        Some(colon_idx) => &token[colon_idx + 1..],
        None => token,
    };

    if utility.is_empty()
        || is_plain_cn_class(utility)
        || matches!(utility, "group" | "peer" | "dark")
        || utility.starts_with("group/")
        || utility.starts_with("peer/")
    {
        return token.to_string();
    }

    if token.starts_with(prefix) && token[prefix.len()..].starts_with(':') {
        return token.to_string();
    }

    format!("{prefix}:{token}")
}

fn transform_class_literals(source: &str, ctx: &TransformContext) -> Result<String> {
    let file =
        syn::parse_file(source).context("failed to parse Rust source for class literal transform")?;

    let mut collector = LiteralCollector::default();
    collector.visit_file(&file);

    let has_tw_prefix = effective_tw_prefix(&ctx.config).is_some();
    let is_rtl = ctx.config.rtl;
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();

    for ((start, end), (value, in_class_context)) in collector.literals {
        let range = start..end;
        let has_cn = contains_cn_token(&value);
        if !has_cn && !((has_tw_prefix || is_rtl) && in_class_context) {
            continue;
        }
        if range.start > range.end
            || range.end > source.len()
            || !source.is_char_boundary(range.start)
            || !source.is_char_boundary(range.end)
        {
            bail!(
                "invalid literal byte range {}..{} for source length {}",
                range.start,
                range.end,
                source.len()
            );
        }

        let transformed = transform_literal_value(&value, ctx);
        if transformed == value {
            continue;
        }

        let orig_literal = &source[range.start..range.end];
        let replacement = encode_rust_string_literal(orig_literal, &transformed);
        edits.push((range, replacement));
    }

    apply_byte_edits(source, edits)
}

#[derive(Default)]
pub(crate) struct LiteralCollector {
    pub(crate) literals: BTreeMap<(usize, usize), (String, bool)>,
    in_class_context: bool,
}

impl LiteralCollector {
    fn record(&mut self, range: Range<usize>, value: String, in_class_context: bool) {
        self.literals
            .entry((range.start, range.end))
            .and_modify(|entry| entry.1 |= in_class_context)
            .or_insert((value, in_class_context));
    }

    fn visit_token_stream(&mut self, stream: TokenStream, in_class_context: bool) {
        let tokens: Vec<TokenTree> = stream.into_iter().collect();
        self.visit_token_slice(&tokens, in_class_context);
    }

    fn visit_token_slice(&mut self, tokens: &[TokenTree], in_class_context: bool) {
        let mut i = 0;
        while i < tokens.len() {
            match &tokens[i] {
                TokenTree::Punct(p) if p.as_char() == '#' => {
                    i += 1;
                    if matches!(tokens.get(i), Some(TokenTree::Punct(p2)) if p2.as_char() == '!') {
                        i += 1;
                    }
                    if matches!(
                        tokens.get(i),
                        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket
                    ) {
                        i += 1;
                    }
                }
                TokenTree::Ident(id) if id == "class" => {
                    let is_single_colon = matches!(
                        tokens.get(i + 1),
                        Some(TokenTree::Punct(p)) if p.as_char() == ':'
                    ) && !matches!(
                        tokens.get(i + 2),
                        Some(TokenTree::Punct(p)) if p.as_char() == ':'
                    );
                    if is_single_colon {
                        let val_start = i + 2;
                        let mut val_end = val_start;
                        while val_end < tokens.len() {
                            if matches!(&tokens[val_end], TokenTree::Punct(p) if p.as_char() == ',')
                            {
                                break;
                            }
                            val_end += 1;
                        }
                        self.visit_token_slice(&tokens[val_start..val_end], true);
                        i = val_end;
                    } else {
                        i += 1;
                    }
                }
                TokenTree::Ident(id) if is_class_helper_ident(&id.to_string()) => {
                    if let Some(TokenTree::Group(group)) = tokens.get(i + 1) {
                        if group.delimiter() == Delimiter::Parenthesis {
                            self.visit_token_stream(group.stream(), true);
                            i += 2;
                            continue;
                        }
                    }
                    i += 1;
                }
                TokenTree::Group(group) => {
                    self.visit_token_stream(group.stream(), in_class_context);
                    i += 1;
                }
                TokenTree::Literal(lit) => {
                    let raw = lit.to_string();
                    if is_rust_string_literal_syntax(&raw) {
                        if let Ok(lit_str) = syn::parse_str::<syn::LitStr>(&raw) {
                            self.record(lit.span().byte_range(), lit_str.value(), in_class_context);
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

fn is_class_const_ident(ident: &str) -> bool {
    ident.to_ascii_uppercase().contains("CLASS")
}

fn is_class_fn_ident(ident: &str) -> bool {
    ident.ends_with("_class") || ident.ends_with("_classes")
}

fn has_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("test"))
}

fn is_class_helper_ident(ident: &str) -> bool {
    ident.starts_with("cn") || ident.starts_with("tw_merge")
}

fn is_class_helper_call(func: &syn::Expr) -> bool {
    match func {
        syn::Expr::Path(expr_path) => expr_path
            .path
            .segments
            .last()
            .is_some_and(|seg| is_class_helper_ident(&seg.ident.to_string())),
        _ => false,
    }
}

impl<'ast> Visit<'ast> for LiteralCollector {
    fn visit_attribute(&mut self, _attr: &'ast syn::Attribute) {
        // Never mutate attribute literals (`#[doc = ...]`, `#[cfg(...)]`, `#[props(...)]`).
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        let prev = self.in_class_context;
        if is_class_const_ident(&node.ident.to_string()) {
            self.in_class_context = true;
        }
        visit::visit_item_const(self, node);
        self.in_class_context = prev;
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        let prev = self.in_class_context;
        if is_class_const_ident(&node.ident.to_string()) {
            self.in_class_context = true;
        }
        visit::visit_item_static(self, node);
        self.in_class_context = prev;
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let prev = self.in_class_context;
        if !has_test_attr(&node.attrs) && is_class_fn_ident(&node.sig.ident.to_string()) {
            self.in_class_context = true;
        }
        visit::visit_item_fn(self, node);
        self.in_class_context = prev;
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        let prev = self.in_class_context;
        if !has_test_attr(&node.attrs) && is_class_fn_ident(&node.sig.ident.to_string()) {
            self.in_class_context = true;
        }
        visit::visit_impl_item_fn(self, node);
        self.in_class_context = prev;
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        visit::visit_expr(self, &node.func);
        let prev = self.in_class_context;
        if is_class_helper_call(&node.func) {
            self.in_class_context = true;
        }
        for arg in &node.args {
            visit::visit_expr(self, arg);
        }
        self.in_class_context = prev;
    }

    fn visit_lit_str(&mut self, lit_str: &'ast syn::LitStr) {
        self.record(
            lit_str.span().byte_range(),
            lit_str.value(),
            self.in_class_context,
        );
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let in_ctx = self.in_class_context;
        self.visit_token_stream(mac.tokens.clone(), in_ctx);
    }
}

fn is_rust_string_literal_syntax(raw: &str) -> bool {
    raw.starts_with('"') || raw.starts_with("r\"") || raw.starts_with("r#")
}

fn is_cn_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn is_plain_cn_class(token: &str) -> bool {
    let Some(rest) = token.strip_prefix("cn-") else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(is_cn_ident_byte)
}

fn contains_cn_token(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if &bytes[i..i + 3] == b"cn-" {
            let left_ok = i == 0 || !is_cn_ident_byte(bytes[i - 1]);
            if left_ok && is_cn_ident_byte(bytes[i + 3]) {
                return true;
            }
        }
        i += 1;
    }
    false
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FormatSegment<'a> {
    Static(&'a str),
    Interpolation(&'a str),
}

pub(crate) fn split_format_segments(input: &str) -> Vec<FormatSegment<'_>> {
    let bytes = input.as_bytes();
    let mut segments = Vec::new();
    let mut static_start = 0;
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    i += 2;
                    continue;
                }
                if let Some(close_idx) = find_interpolation_end(input, i) {
                    if static_start < i {
                        segments.push(FormatSegment::Static(&input[static_start..i]));
                    }
                    segments.push(FormatSegment::Interpolation(&input[i..=close_idx]));
                    i = close_idx + 1;
                    static_start = i;
                } else {
                    break;
                }
            }
            b'}' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                    i += 2;
                    continue;
                }
                i += 1;
            }
            _ => {
                let ch = input[i..].chars().next().expect("valid char boundary");
                i += ch.len_utf8();
            }
        }
    }

    if static_start < input.len() {
        segments.push(FormatSegment::Static(&input[static_start..]));
    }

    segments
}

fn find_interpolation_end(s: &str, open_idx: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = open_idx + 1;
    let mut depth: usize = 1;
    let mut in_double_quote = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_double_quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double_quote = false;
            }
            i += 1;
            continue;
        }

        match b {
            b'"' => {
                in_double_quote = true;
                i += 1;
            }
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }

    None
}

fn transform_literal_value(value: &str, ctx: &TransformContext) -> String {
    let segments = split_format_segments(value);
    let has_tw_prefix = effective_tw_prefix(&ctx.config).is_some();
    let is_rtl = ctx.config.rtl;
    let mut out = String::with_capacity(value.len());

    for (idx, seg) in segments.iter().enumerate() {
        match seg {
            FormatSegment::Interpolation(expr) => out.push_str(expr),
            FormatSegment::Static(static_part) => {
                if !contains_cn_token(static_part) && !has_tw_prefix && !is_rtl {
                    out.push_str(static_part);
                    continue;
                }

                let prev_is_interp =
                    idx > 0 && matches!(segments[idx - 1], FormatSegment::Interpolation(_));
                let next_is_interp = idx + 1 < segments.len()
                    && matches!(segments[idx + 1], FormatSegment::Interpolation(_));
                let had_leading_ws = static_part.starts_with(char::is_whitespace);
                let had_trailing_ws = static_part.ends_with(char::is_whitespace);

                let transformed = transform_static_class_segment(static_part, ctx);
                if transformed.is_empty() {
                    if prev_is_interp && next_is_interp && (had_leading_ws || had_trailing_ws) {
                        out.push(' ');
                    }
                } else {
                    if prev_is_interp && had_leading_ws {
                        out.push(' ');
                    }
                    out.push_str(&transformed);
                    if next_is_interp && had_trailing_ws {
                        out.push(' ');
                    }
                }
            }
        }
    }

    out
}

fn transform_static_class_segment(segment: &str, ctx: &TransformContext) -> String {
    let is_inverted = matches!(
        ctx.config.menu_color,
        MenuColor::Inverted | MenuColor::InvertedTranslucent
    );
    let is_translucent = matches!(
        ctx.config.menu_color,
        MenuColor::DefaultTranslucent | MenuColor::InvertedTranslucent
    );
    let has_font_heading = ctx.css_content.contains("--font-heading:");

    let mut tokens: Vec<&str> = Vec::new();
    let mut saw_translucent = false;

    for token in segment.split_whitespace() {
        match token {
            "cn-menu-target" => {
                if is_inverted {
                    tokens.push("dark");
                }
            }
            "cn-menu-translucent" => {
                saw_translucent = true;
            }
            "cn-font-heading" => {
                if has_font_heading {
                    tokens.push("font-heading");
                }
            }
            "cn-rtl-flip" => {
                if ctx.config.rtl {
                    tokens.push("rtl:rotate-180");
                }
            }
            other if is_plain_cn_class(other) => {
                // transform_cleanup: strip all remaining cn-* tokens (e.g. cn-logical-sides)
            }
            other => {
                tokens.push(other);
            }
        }
    }

    let joined = tokens.join(" ");
    let after_cleanup = if saw_translucent && is_translucent {
        if joined.is_empty() {
            tw_merge::merge::tw_merge_slice(&[TRANSLUCENT_CLASSES])
        } else {
            tw_merge::merge::tw_merge_slice(&[joined.as_str(), TRANSLUCENT_CLASSES])
        }
    } else {
        joined
    };

    let after_rtl = if ctx.config.rtl {
        crate::transform_rtl::apply_rtl_classes(&after_cleanup)
    } else {
        after_cleanup
    };

    if let Some(prefix) = effective_tw_prefix(&ctx.config) {
        apply_tw_prefix(&after_rtl, prefix)
    } else {
        after_rtl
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

pub(crate) fn encode_rust_string_literal(orig_literal: &str, new_value: &str) -> String {
    if let Some(after_r) = orig_literal.strip_prefix('r') {
        if after_r.starts_with('"') || after_r.starts_with('#') {
            let orig_hashes = after_r.bytes().take_while(|&b| b == b'#').count();
            let mut hashes = orig_hashes;
            loop {
                let mut closing = String::with_capacity(1 + hashes);
                closing.push('"');
                for _ in 0..hashes {
                    closing.push('#');
                }
                if !new_value.contains(&closing) {
                    let mut out = String::with_capacity(new_value.len() + 3 + hashes * 2);
                    out.push('r');
                    for _ in 0..hashes {
                        out.push('#');
                    }
                    out.push('"');
                    out.push_str(new_value);
                    out.push('"');
                    for _ in 0..hashes {
                        out.push('#');
                    }
                    return out;
                }
                hashes += 1;
            }
        }
    }

    let mut out = String::with_capacity(new_value.len() + 2);
    out.push('"');
    for ch in new_value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_canonical_imports_to_custom_aliases_losslessly() {
        let mut cfg = ComponentsJson::default();
        cfg.aliases.components = "crate::kit".to_string();
        cfg.aliases.utils = "crate::shared::cn_utils".to_string();
        cfg.aliases.ui = Some("crate::design::primitives".to_string());
        cfg.aliases.hooks = Some("crate::app_hooks".to_string());

        let src = r#"// Preserved header comment
use crate::lib::utils::cn;
use crate::components::icons::Check;
use crate::components::ui::button::Button;
use crate::hooks::use_mobile::use_is_mobile;

pub fn demo() -> Element {
    let _inline = crate::lib::utils::cn(["flex"]);
    rsx! {
        div {
            crate::components::icons::Check {}
        }
    }
}
"#;

        let ctx = TransformContext::new(cfg, "");
        let out = transform_rust_source(src, &ctx).unwrap();

        assert!(out.contains("// Preserved header comment"));
        assert!(out.contains("use crate::shared::cn_utils::cn;"));
        assert!(out.contains("use crate::kit::icons::Check;"));
        assert!(out.contains("use crate::design::primitives::button::Button;"));
        assert!(out.contains("use crate::app_hooks::use_mobile::use_is_mobile;"));
        assert!(out.contains("let _inline = crate::shared::cn_utils::cn([\"flex\"]);"));
        assert!(out.contains("crate::kit::icons::Check {}"));
    }

    #[test]
    fn transforms_menu_font_and_cleanup_markers_inside_rsx_and_interpolations() {
        let mut cfg = ComponentsJson::default();
        cfg.menu_color = MenuColor::InvertedTranslucent;
        let ctx = TransformContext::new(cfg, ":root { --font-heading: Inter; }");

        let src = r#"
pub fn menu(extra: &str) -> Element {
    rsx! {
        div {
            class: "bg-popover cn-menu-target cn-menu-translucent cn-font-heading cn-logical-sides cn-rtl-flip {extra}",
        }
    }
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();
        assert!(out.contains("dark"));
        assert!(out.contains("bg-popover/70"));
        assert!(out.contains("before:backdrop-blur-2xl"));
        assert!(out.contains("font-heading"));
        assert!(out.contains("{extra}"));
        assert!(!out.contains("cn-menu-target"));
        assert!(!out.contains("cn-menu-translucent"));
        assert!(!out.contains("cn-font-heading"));
        assert!(!out.contains("cn-logical-sides"));
        assert!(!out.contains("cn-rtl-flip"));
    }

    #[test]
    fn strips_menu_and_font_markers_when_default_and_no_font_heading() {
        let cfg = ComponentsJson::default();
        let ctx = TransformContext::new(cfg, ":root { --background: white; }");

        let src = r#"
pub fn plain() -> &'static str {
    "flex cn-menu-target cn-menu-translucent cn-font-heading cn-logical-sides gap-2"
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();
        assert!(out.contains("\"flex gap-2\""));
    }

    #[test]
    fn apply_tw_prefix_handles_v4_variants_negatives_arbitrary_important_and_idempotency() {
        assert_eq!(apply_tw_prefix("flex items-center", "tw"), "tw:flex tw:items-center");
        assert_eq!(apply_tw_prefix("flex", "tw:"), "tw:flex");
        assert_eq!(apply_tw_prefix("flex", "  "), "flex");

        // Variants, negatives, and Tailwind v4 `!` important suffix (leading v4 prefix)
        assert_eq!(apply_tw_prefix("hover:bg-primary", "tw"), "tw:hover:bg-primary");
        assert_eq!(apply_tw_prefix("-mt-4", "tw"), "tw:-mt-4");
        assert_eq!(apply_tw_prefix("md:-translate-x-1/2", "tw"), "tw:md:-translate-x-1/2");
        assert_eq!(apply_tw_prefix("animate-none!", "tw"), "tw:animate-none!");
        assert_eq!(
            apply_tw_prefix("**:data-[slot$=-item]:focus:bg-foreground/10", "tw"),
            "tw:**:data-[slot$=-item]:focus:bg-foreground/10"
        );

        // Arbitrary values with colons and parens must NOT be split inside brackets/parens
        assert_eq!(
            apply_tw_prefix("bg-[url(https://example.com/a.png)]", "tw"),
            "tw:bg-[url(https://example.com/a.png)]"
        );
        assert_eq!(
            apply_tw_prefix("data-[state=open]:bg-accent", "tw"),
            "tw:data-[state=open]:bg-accent"
        );
        assert_eq!(
            apply_tw_prefix("dark:hover:text-[color:var(--fg)]", "tw"),
            "tw:dark:hover:text-[color:var(--fg)]"
        );

        // group / peer / dark preservation
        assert_eq!(
            apply_tw_prefix("group group/sidebar peer peer/input dark flex", "tw"),
            "group group/sidebar peer peer/input dark tw:flex"
        );

        // Idempotency on already-prefixed classes
        let once = apply_tw_prefix(
            "flex hover:bg-primary -mt-4 animate-none! **:data-[slot$=-item]:focus:bg-foreground/10 group",
            "tw",
        );
        let twice = apply_tw_prefix(&once, "tw");
        assert_eq!(once, twice);

        // {expr} interpolation preservation
        assert_eq!(
            apply_tw_prefix("flex {extra} hover:bg-accent", "tw"),
            "tw:flex {extra} tw:hover:bg-accent"
        );
    }

    #[test]
    fn transforms_class_contexts_only_and_preserves_non_class_literals_with_tw_prefix() {
        let mut cfg = ComponentsJson::default();
        cfg.tailwind.prefix = Some("tw".to_string());
        cfg.menu_color = MenuColor::Inverted;
        let ctx = TransformContext::new(cfg, ":root { --font-heading: Inter; }");

        let src = r#"
const BUTTON_CLASSES: &str = "inline-flex items-center hover:bg-primary -mt-1";
static CARD_CLASS: &str = "rounded-lg border";
const DIALOG_ROLE: &str = "dialog";

pub fn button_view(extra: &str) -> Element {
    let merged = cn(["px-4 py-2", extra]);
    let merged2 = tw_merge_slice(&["text-sm", "font-medium"]);
    let menu_cls = "bg-popover cn-menu-target cn-font-heading";
    rsx! {
        div {
            id: "main-dialog",
            role: "dialog",
            data_slot: "button",
            aria_label: "Close dialog",
            class: "flex gap-2 {extra} data-[state=open]:bg-accent",
            "Submit button text"
        }
    }
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();

        // Class contexts are prefixed
        assert!(out.contains(
            r#"const BUTTON_CLASSES: &str = "tw:inline-flex tw:items-center tw:hover:bg-primary tw:-mt-1";"#
        ));
        assert!(out.contains(r#"static CARD_CLASS: &str = "tw:rounded-lg tw:border";"#));
        assert!(out.contains(r#"let merged = cn(["tw:px-4 tw:py-2", extra]);"#));
        assert!(out.contains(r#"let merged2 = tw_merge_slice(&["tw:text-sm", "tw:font-medium"]);"#));
        assert!(out.contains(r#"let menu_cls = "tw:bg-popover dark tw:font-heading";"#));
        assert!(out.contains(
            r#"class: "tw:flex tw:gap-2 {extra} tw:data-[state=open]:bg-accent","#
        ));

        // Non-class literals are untouched
        assert!(out.contains(r#"const DIALOG_ROLE: &str = "dialog";"#));
        assert!(out.contains(r#"id: "main-dialog","#));
        assert!(out.contains(r#"role: "dialog","#));
        assert!(out.contains(r#"data_slot: "button","#));
        assert!(out.contains(r#"aria_label: "Close dialog","#));
        assert!(out.contains(r#""Submit button text""#));
    }

    #[test]
    fn combines_rtl_and_tw_prefix_with_cn_rtl_flip_and_logical_utilities() {
        let mut cfg = ComponentsJson::default();
        cfg.rtl = true;
        cfg.tailwind.prefix = Some("tw".to_string());
        let ctx = TransformContext::new(cfg, "");

        let src = r#"
const ICON_CLASS: &str = "ml-2 pr-4 cn-rtl-flip space-x-2 border-ring";

pub fn rtl_view(extra: &str) -> Element {
    rsx! {
        div {
            role: "ml-2",
            class: "ml-2 pr-4 cn-rtl-flip {extra}",
            "ml-2 untouched copy"
        }
    }
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();
        syn::parse_file(&out).expect("combined RTL + tw prefix output must parse cleanly");

        assert!(out.contains(
            r#"const ICON_CLASS: &str = "tw:ms-2 tw:pe-4 tw:rtl:rotate-180 tw:space-x-2 tw:rtl:space-x-reverse tw:border-ring";"#
        ));
        assert!(out.contains(
            r#"class: "tw:ms-2 tw:pe-4 tw:rtl:rotate-180 {extra}","#
        ));
        assert!(out.contains(r#"role: "ml-2","#));
        assert!(out.contains(r#""ml-2 untouched copy""#));
    }

    #[test]
    fn transforms_class_returning_functions_and_methods_for_rtl_and_tw_prefix() {
        let src = r#"
pub struct ButtonSize;

impl ButtonSize {
    fn cn_class(&self) -> &'static str {
        "pr-2 pl-2"
    }
}

fn carousel_item_classes() -> &'static str {
    "-ml-4 pl-4"
}

#[test]
fn test_untouched_class() {
    let _ = "pr-2 pl-2";
}
"#;

        // 1. Standalone RTL transform (`transform_rtl_source`)
        let rtl_only = crate::transform_rtl::transform_rtl_source(src)
            .expect("RTL transform should succeed");
        syn::parse_file(&rtl_only).expect("RTL output must parse");
        assert!(rtl_only.contains(r#""pe-2 ps-2""#), "rtl_only:\n{rtl_only}");
        assert!(rtl_only.contains(r#""-ms-4 ps-4""#), "rtl_only:\n{rtl_only}");
        assert!(
            rtl_only.contains(r#"let _ = "pr-2 pl-2";"#),
            "#[test] fn must remain untouched:\n{rtl_only}"
        );

        // 2. Full pipeline with `rtl = true` and `tailwind.prefix = Some("tw")`
        let mut cfg = ComponentsJson::default();
        cfg.rtl = true;
        cfg.tailwind.prefix = Some("tw".to_string());
        let ctx = TransformContext::new(cfg, "");
        let combined = transform_rust_source(src, &ctx).expect("combined transform should succeed");
        syn::parse_file(&combined).expect("combined output must parse");
        assert!(
            combined.contains(r#""tw:pe-2 tw:ps-2""#),
            "combined:\n{combined}"
        );
        assert!(
            combined.contains(r#""tw:-ms-4 tw:ps-4""#),
            "combined:\n{combined}"
        );
        assert!(
            combined.contains(r#"let _ = "pr-2 pl-2";"#),
            "#[test] fn must remain untouched:\n{combined}"
        );
    }
}
