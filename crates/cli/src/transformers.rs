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

/// Exact translucent ARIA menu focus class matching `.cn-menu-translucent-aria` in `style-*.css`.
pub const TRANSLUCENT_ARIA_CLASSES: &str = "**:data-[slot$=-item]:data-focused:bg-foreground/10";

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
        let src_root = config
            .aliases
            .src_root
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("src");
        let components_subpath = alias_to_crate_subpath(&config.aliases.components, src_root);
        let utils_subpath = alias_to_crate_subpath(&config.aliases.utils, src_root);
        let icons_subpath = format!("{components_subpath}::icons");
        let ui_subpath = config
            .aliases
            .ui
            .as_deref()
            .map(|a| alias_to_crate_subpath(a, src_root))
            .unwrap_or_else(|| format!("{components_subpath}::ui"));
        let hooks_subpath = config
            .aliases
            .hooks
            .as_deref()
            .map(|a| alias_to_crate_subpath(a, src_root))
            .unwrap_or_else(|| "hooks".to_string());
        let lib_subpath = config
            .aliases
            .lib
            .as_deref()
            .map(|a| alias_to_crate_subpath(a, src_root))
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

fn alias_to_crate_subpath(alias: &str, src_root: &str) -> String {
    let trimmed = alias.trim();
    let without_prefix = trimmed
        .strip_prefix("crate::")
        .or_else(|| trimmed.strip_prefix("@/"))
        .or_else(|| trimmed.strip_prefix("~/"))
        .or_else(|| trimmed.strip_prefix("./"))
        .or_else(|| trimmed.strip_prefix('/'))
        .unwrap_or(trimmed);
    let normalized = without_prefix.replace("::", "/").replace('\\', "/");
    let mut segments: Vec<String> = normalized
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .map(|s| s.replace('-', "_"))
        .collect();
    let src_segments: Vec<String> = src_root
        .replace('\\', "/")
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .map(|s| s.replace('-', "_"))
        .collect();
    if !src_segments.is_empty() && segments.starts_with(&src_segments) {
        segments.drain(..src_segments.len());
    }
    segments.join("::")
}

fn transform_imports(source: &str, config: &ComponentsJson) -> Result<String> {
    let targets = AliasTargets::from_config(config);
    if targets.is_all_default() {
        return Ok(source.to_string());
    }

    let file = syn::parse_file(source).context("failed to parse Rust source for import transform")?;
    let mut visitor = ImportRewriter {
        source,
        targets: &targets,
        edits: Vec::new(),
    };
    visitor.visit_file(&file);
    apply_byte_edits(source, visitor.edits)
}

struct ImportRewriter<'a> {
    source: &'a str,
    targets: &'a AliasTargets,
    edits: Vec<(Range<usize>, String)>,
}

impl ImportRewriter<'_> {
    fn push_if_changed(&mut self, range: Range<usize>, canonical: &str, replacement: &str) {
        if replacement != canonical {
            self.edits.push((range, replacement.to_string()));
        }
    }

    fn visit_crate_use_tree(&mut self, tree: &UseTree, inside_outer_group: bool) {
        match tree {
            UseTree::Path(p) => {
                let first = p.ident.to_string();
                let first_range = p.ident.span().byte_range();
                match first.as_str() {
                    "lib" => {
                        if let UseTree::Group(g) = &*p.tree {
                            let needs_split = self.targets.utils_subpath
                                != format!("{}::utils", self.targets.lib_subpath)
                                && g.items.iter().any(|item| {
                                    match_second_segment(item, "utils")
                                        .is_some_and(|(_, is_utils)| is_utils)
                                });
                            if needs_split {
                                let rewritten = self.rewrite_grouped_children(
                                    g,
                                    &self.targets.lib_subpath,
                                    &[("utils", self.targets.utils_subpath.as_str())],
                                    inside_outer_group,
                                );
                                let group_end = g.brace_token.span.close().byte_range().end;
                                self.edits.push((first_range.start..group_end, rewritten));
                                return;
                            }
                        }
                        if let Some((second_range, is_utils)) = match_second_segment(&p.tree, "utils")
                            && is_utils {
                                self.push_if_changed(
                                    first_range.start..second_range.end,
                                    "lib::utils",
                                    &self.targets.utils_subpath,
                                );
                                return;
                            }
                        self.push_if_changed(first_range, "lib", &self.targets.lib_subpath);
                    }
                    "components" => {
                        if let UseTree::Group(g) = &*p.tree {
                            let icons_diverged = self.targets.icons_subpath
                                != format!("{}::icons", self.targets.components_subpath);
                            let ui_diverged = self.targets.ui_subpath
                                != format!("{}::ui", self.targets.components_subpath);
                            let needs_split = g.items.iter().any(|item| {
                                match match_second_segment_any(item, &["icons", "ui"]) {
                                    Some((_, "icons")) => icons_diverged,
                                    Some((_, "ui")) => ui_diverged,
                                    _ => false,
                                }
                            });
                            if needs_split {
                                let rewritten = self.rewrite_grouped_children(
                                    g,
                                    &self.targets.components_subpath,
                                    &[
                                        ("icons", self.targets.icons_subpath.as_str()),
                                        ("ui", self.targets.ui_subpath.as_str()),
                                    ],
                                    inside_outer_group,
                                );
                                let group_end = g.brace_token.span.close().byte_range().end;
                                self.edits.push((first_range.start..group_end, rewritten));
                                return;
                            }
                        }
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
                    self.visit_crate_use_tree(item, true);
                }
            }
            _ => {}
        }
    }

    fn rewrite_grouped_children(
        &self,
        group: &syn::UseGroup,
        default_parent: &str,
        overrides: &[(&str, &str)],
        inside_outer_group: bool,
    ) -> String {
        let mut parts = Vec::with_capacity(group.items.len());
        for item in &group.items {
            let item_range = use_tree_byte_range(item);
            let item_src = &self.source[item_range.clone()];

            if let Some((ident_range, matched_override)) = overrides.iter().find_map(|&(key, target)| {
                let (r, is_match) = match_second_segment(item, key)?;
                is_match.then_some((r, target))
            }) {
                let tail = &self.source[ident_range.end..item_range.end];
                parts.push(format!("{matched_override}{tail}"));
            } else if let Some((ident_range, true)) = match_second_segment(item, "self") {
                let tail = &self.source[ident_range.end..item_range.end];
                parts.push(format!("{default_parent}{tail}"));
            } else {
                parts.push(format!("{default_parent}::{item_src}"));
            }
        }

        let joined = parts.join(", ");
        if inside_outer_group {
            joined
        } else {
            format!("{{{joined}}}")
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
                            if is_double_colon
                                && let TokenTree::Ident(next_ident) = &tokens[cursor + 2] {
                                    chain.push(next_ident.clone());
                                    cursor += 3;
                                    continue;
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

fn use_tree_byte_range(tree: &UseTree) -> Range<usize> {
    match tree {
        UseTree::Path(p) => {
            let start = p.ident.span().byte_range().start;
            let end = use_tree_byte_range(&p.tree).end;
            start..end
        }
        UseTree::Name(n) => n.ident.span().byte_range(),
        UseTree::Rename(r) => {
            let start = r.ident.span().byte_range().start;
            let end = r.rename.span().byte_range().end;
            start..end
        }
        UseTree::Glob(g) => g.star_token.span.byte_range(),
        UseTree::Group(g) => {
            let start = g.brace_token.span.open().byte_range().start;
            let end = g.brace_token.span.close().byte_range().end;
            start..end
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
        if let UseTree::Path(p) = &node.tree
            && p.ident == "crate" {
                self.visit_crate_use_tree(&p.tree, false);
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
        if !in_class_context {
            continue;
        }
        let range = start..end;
        let has_cn = contains_cn_token(&value);
        if !has_cn && !has_tw_prefix && !is_rtl {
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
                        let val_end = find_class_attr_value_end(tokens, val_start);
                        self.visit_token_slice(&tokens[val_start..val_end], true);
                        i = val_end;
                    } else {
                        i += 1;
                    }
                }
                TokenTree::Ident(id) if is_class_helper_ident(&id.to_string()) => {
                    if let Some(TokenTree::Group(group)) = tokens.get(i + 1)
                        && group.delimiter() == Delimiter::Parenthesis {
                            self.visit_token_stream(group.stream(), true);
                            i += 2;
                            continue;
                        }
                    i += 1;
                }
                TokenTree::Group(group) => {
                    self.visit_token_stream(group.stream(), in_class_context);
                    i += 1;
                }
                TokenTree::Literal(lit) => {
                    let raw = lit.to_string();
                    if is_rust_string_literal_syntax(&raw)
                        && let Ok(lit_str) = syn::parse_str::<syn::LitStr>(&raw) {
                            self.record(lit.span().byte_range(), lit_str.value(), in_class_context);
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

fn find_class_attr_value_end(tokens: &[TokenTree], val_start: usize) -> usize {
    let mut val_end = val_start;
    let mut in_ctrl_header = false;

    while val_end < tokens.len() {
        let tok = &tokens[val_end];
        if matches!(tok, TokenTree::Punct(p) if p.as_char() == ',' || p.as_char() == ';') {
            break;
        }

        if val_end > val_start {
            let prev = &tokens[val_end - 1];
            let prev_is_atom = is_complete_expr_atom(prev);

            if prev_is_atom {
                match tok {
                    TokenTree::Punct(p)
                        if p.as_char() == '.'
                            && matches!(
                                tokens.get(val_end + 1),
                                Some(TokenTree::Punct(p2)) if p2.as_char() == '.'
                            ) =>
                    {
                        // RSX spread attribute `..props.attributes`
                        break;
                    }
                    TokenTree::Punct(_) => {}
                    TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {
                        if in_ctrl_header {
                            in_ctrl_header = false;
                            val_end += 1;
                            continue;
                        }
                        break;
                    }
                    TokenTree::Group(g)
                        if matches!(g.delimiter(), Delimiter::Parenthesis | Delimiter::Bracket) =>
                    {
                        if matches!(prev, TokenTree::Literal(_)) {
                            break;
                        }
                    }
                    TokenTree::Literal(_) => {
                        break;
                    }
                    TokenTree::Ident(next_id) => {
                        let s = next_id.to_string();
                        if !matches!(s.as_str(), "else" | "as") {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }

        match tok {
            TokenTree::Ident(id) if id == "if" || id == "match" => {
                in_ctrl_header = true;
            }
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {
                in_ctrl_header = false;
            }
            _ => {}
        }

        val_end += 1;
    }

    val_end
}

fn is_complete_expr_atom(tok: &TokenTree) -> bool {
    match tok {
        TokenTree::Literal(_) | TokenTree::Group(_) => true,
        TokenTree::Ident(id) => !matches!(
            id.to_string().as_str(),
            "if" | "else"
                | "match"
                | "in"
                | "as"
                | "ref"
                | "mut"
                | "move"
                | "async"
                | "unsafe"
                | "return"
                | "break"
                | "continue"
                | "let"
                | "dyn"
                | "const"
        ),
        TokenTree::Punct(_) => false,
    }
}

fn has_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("test")
            || a.path()
                .segments
                .last()
                .is_some_and(|seg| seg.ident == "test")
    })
}

fn has_cfg_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(is_cfg_test_attr)
}

fn is_cfg_test_attr(attr: &syn::Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    let Ok(meta) = attr.parse_args::<syn::Meta>() else {
        return false;
    };
    meta_requires_test(&meta)
}

fn meta_requires_test(meta: &syn::Meta) -> bool {
    match meta {
        syn::Meta::Path(path) => path.is_ident("test"),
        syn::Meta::List(list) if list.path.is_ident("all") || list.path.is_ident("any") => {
            let Ok(nested) = list.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            ) else {
                return false;
            };
            nested.iter().any(meta_requires_test)
        }
        _ => false,
    }
}

fn is_test_only_attrs(attrs: &[syn::Attribute]) -> bool {
    has_test_attr(attrs) || has_cfg_test_attr(attrs)
}

fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Const(i) => &i.attrs,
        syn::Item::Enum(i) => &i.attrs,
        syn::Item::ExternCrate(i) => &i.attrs,
        syn::Item::Fn(i) => &i.attrs,
        syn::Item::ForeignMod(i) => &i.attrs,
        syn::Item::Impl(i) => &i.attrs,
        syn::Item::Macro(i) => &i.attrs,
        syn::Item::Mod(i) => &i.attrs,
        syn::Item::Static(i) => &i.attrs,
        syn::Item::Struct(i) => &i.attrs,
        syn::Item::Trait(i) => &i.attrs,
        syn::Item::TraitAlias(i) => &i.attrs,
        syn::Item::Type(i) => &i.attrs,
        syn::Item::Union(i) => &i.attrs,
        syn::Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

fn impl_item_attrs(item: &syn::ImplItem) -> &[syn::Attribute] {
    match item {
        syn::ImplItem::Const(i) => &i.attrs,
        syn::ImplItem::Fn(i) => &i.attrs,
        syn::ImplItem::Type(i) => &i.attrs,
        syn::ImplItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}

fn is_class_helper_ident(ident: &str) -> bool {
    ident.starts_with("cn") || ident.starts_with("tw_merge") || ident == "merge_classes"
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

    fn visit_item(&mut self, node: &'ast syn::Item) {
        if is_test_only_attrs(item_attrs(node)) {
            return;
        }
        visit::visit_item(self, node);
    }

    fn visit_impl_item(&mut self, node: &'ast syn::ImplItem) {
        if is_test_only_attrs(impl_item_attrs(node)) {
            return;
        }
        visit::visit_impl_item(self, node);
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
    let mut saw_translucent_aria = false;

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
            "cn-menu-translucent-aria" => {
                saw_translucent_aria = true;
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
    let after_cleanup = if is_translucent && (saw_translucent || saw_translucent_aria) {
        let mut parts: Vec<&str> = Vec::with_capacity(3);
        if !joined.is_empty() {
            parts.push(joined.as_str());
        }
        if saw_translucent {
            parts.push(TRANSLUCENT_CLASSES);
        }
        if saw_translucent_aria {
            parts.push(TRANSLUCENT_ARIA_CLASSES);
        }
        merge_with_named_marker_shield(&parts.join(" "))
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

fn contains_named_marker(input: &str) -> bool {
    input.contains("group/") || input.contains("peer/") || input.contains("@container/")
}

fn is_named_marker_token(token: &str) -> bool {
    let raw = match find_last_top_level_colon(token) {
        Some(idx) => &token[idx + 1..],
        None => token,
    };
    let core = raw.trim_start_matches('!').trim_end_matches('!');
    core.strip_prefix("group/")
        .or_else(|| core.strip_prefix("peer/"))
        .or_else(|| core.strip_prefix("@container/"))
        .is_some_and(|suffix| !suffix.is_empty())
}

/// Shields Tailwind v4 named markers (`group/<name>`, `peer/<name>`, `@container/<name>`)
/// from `tw_merge 0.1` collisions with unnamed `group` / `peer` / `@container` tokens.
fn merge_with_named_marker_shield(input: &str) -> String {
    if !contains_named_marker(input) {
        return tw_merge::merge::tw_merge_slice(&[input]);
    }

    let tokens: Vec<&str> = input.split_whitespace().collect();
    let mut markers: Vec<(String, &str)> = Vec::new();
    let mut shielded_tokens: Vec<String> = Vec::with_capacity(tokens.len());
    let mut sentinel_id = 0usize;

    for (idx, &tok) in tokens.iter().enumerate() {
        if is_named_marker_token(tok) {
            if tokens[idx + 1..].contains(&tok) {
                continue;
            }
            let sentinel = loop {
                let candidate = format!("twm-marker-shield-{sentinel_id}");
                sentinel_id += 1;
                if !input.contains(&candidate) {
                    break candidate;
                }
            };
            shielded_tokens.push(sentinel.clone());
            markers.push((sentinel, tok));
        } else {
            shielded_tokens.push(tok.to_owned());
        }
    }

    if markers.is_empty() {
        return tw_merge::merge::tw_merge_slice(&[input]);
    }

    let shielded = shielded_tokens.join(" ");
    let merged = tw_merge::merge::tw_merge_slice(&[shielded.as_str()]);

    let restored: Vec<&str> = merged
        .split_whitespace()
        .map(|tok| {
            markers
                .iter()
                .find(|(sentinel, _)| sentinel == tok)
                .map_or(tok, |(_, orig)| *orig)
        })
        .collect();
    restored.join(" ")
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
    if let Some(after_r) = orig_literal.strip_prefix('r')
        && (after_r.starts_with('"') || after_r.starts_with('#')) {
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
        let cfg = ComponentsJson {
            menu_color: MenuColor::InvertedTranslucent,
            ..Default::default()
        };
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
pub fn plain_class() -> &'static str {
    "flex cn-menu-target cn-menu-translucent cn-menu-translucent-aria cn-font-heading cn-logical-sides gap-2"
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();
        assert!(out.contains("\"flex gap-2\""));
        assert!(!out.contains("cn-menu-translucent-aria"));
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
    let menu_cls = cn(["bg-popover cn-menu-target cn-font-heading"]);
    let non_class_cn = "bg-popover cn-menu-target cn-rtl-flip";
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
        assert!(out.contains(r#"let menu_cls = cn(["tw:bg-popover dark tw:font-heading"]);"#));
        assert!(out.contains(r#"let non_class_cn = "bg-popover cn-menu-target cn-rtl-flip";"#));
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
        let mut cfg = ComponentsJson {
            rtl: true,
            ..Default::default()
        };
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
        let mut cfg = ComponentsJson {
            rtl: true,
            ..Default::default()
        };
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

    #[test]
    fn strips_src_root_from_aliases_and_rewrites_grouped_use_trees() {
        let mut cfg = ComponentsJson::default();
        cfg.aliases.components = "src/kit".to_string();
        cfg.aliases.ui = Some("src/design/ui".to_string());
        cfg.aliases.utils = "src/utils".to_string();
        cfg.aliases.hooks = Some("src/app_hooks".to_string());

        let src = r#"
use crate::components::{icons::Check, ui::button::Button};
use crate::{lib::{utils::cn, helpers::Fmt}, components::{icons::{X, ChevronDown}, ui::{card::Card}}};
use crate::hooks::use_mobile::use_is_mobile;
"#;

        let ctx = TransformContext::new(cfg, "");
        let out = transform_rust_source(src, &ctx).unwrap();
        syn::parse_file(&out).expect("rewritten grouped imports must parse cleanly");

        assert!(
            out.contains("use crate::{kit::icons::Check, design::ui::button::Button};"),
            "unexpected grouped components rewrite:\n{out}"
        );
        assert!(
            out.contains("use crate::{utils::cn, lib::helpers::Fmt, kit::icons::{X, ChevronDown}, design::ui::{card::Card}};"),
            "unexpected nested crate group rewrite:\n{out}"
        );
        assert!(
            out.contains("use crate::app_hooks::use_mobile::use_is_mobile;"),
            "unexpected hooks rewrite:\n{out}"
        );
        assert!(
            !out.contains("crate::src::"),
            "src_root prefix must never leak into crate:: paths:\n{out}"
        );
    }

    #[test]
    fn recognizes_merge_classes_and_terminates_commaless_rsx_class_context() {
        let mut cfg = ComponentsJson {
            rtl: true,
            ..Default::default()
        };
        cfg.tailwind.prefix = Some("tw".to_string());
        let ctx = TransformContext::new(cfg, "");

        let src = r#"
pub fn demo(cond: bool, extra: &str) -> Element {
    let cls = merge_classes(&["ml-2 pr-4", extra]);
    rsx! {
        div {
            class: "ml-2 cn-logical-sides"
            div { "ml-2 untouched child text" }
        }
        section {
            class: if cond { "pl-2" } else { "pr-2" }
            span { "pl-2 untouched sibling text" }
        }
        p {
            class: "mr-2"
            {extra}
        }
    }
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();
        syn::parse_file(&out).expect("output must parse cleanly");

        assert!(
            out.contains(r#"merge_classes(&["tw:ms-2 tw:pe-4", extra])"#),
            "merge_classes must be treated as class context:\n{out}"
        );
        assert!(
            out.contains(r#"class: "tw:ms-2""#),
            "commaless class attr must still transform:\n{out}"
        );
        assert!(
            out.contains(r#"div { "ml-2 untouched child text" }"#),
            "child element after commaless class attr must stay untouched:\n{out}"
        );
        assert!(
            out.contains(r#"class: if cond { "tw:ps-2" } else { "tw:pe-2" }"#),
            "if/else class expr must transform:\n{out}"
        );
        assert!(
            out.contains(r#"span { "pl-2 untouched sibling text" }"#),
            "child element after if/else class expr must stay untouched:\n{out}"
        );
        assert!(
            out.contains(r#"class: "tw:me-2""#),
            "class before brace child must transform:\n{out}"
        );
    }

    #[test]
    fn preserves_non_class_cn_literals_and_skips_cfg_test_and_test_items() {
        let mut cfg = ComponentsJson {
            rtl: true,
            menu_color: MenuColor::InvertedTranslucent,
            ..Default::default()
        };
        cfg.tailwind.prefix = Some("tw".to_string());
        let ctx = TransformContext::new(cfg, "");

        let src = r#"
fn render_icon(props_class: Option<&str>) -> bool {
    let shield = format!("twm-marker-shield-0");
    let legacy_shield = "cn-marker-shield-0";
    let _ = (shield, legacy_shield);
    props_class.is_some_and(|c| c.split_whitespace().any(|t| t == "cn-rtl-flip"))
}

#[test]
fn standalone_test_keeps_cn_and_rsx_literals() {
    let cls = cn(["ml-2 cn-menu-target cn-menu-translucent"]);
    let _ = rsx! { div { class: "ml-2 cn-rtl-flip" } };
    let _ = cls;
}

#[cfg(test)]
mod tests {
    const TEST_CLASS: &str = "ml-2 cn-menu-target cn-rtl-flip";

    fn helper_class() -> &'static str {
        "pr-4 cn-logical-sides"
    }

    #[test]
    fn asserts_markers() {
        let _ = cn(["ml-2 cn-menu-translucent"]);
    }
}
"#;

        let out = transform_rust_source(src, &ctx).unwrap();
        syn::parse_file(&out).expect("output must parse cleanly");
        assert_eq!(
            out, src,
            "non-class literals, #[test] fns, and #[cfg(test)] mods must remain completely untouched"
        );
    }

    #[test]
    fn shields_named_markers_during_translucent_merge_and_handles_translucent_aria() {
        let src = r#"
const COMBOBOX_CONTENT_BASE_CLASS: &str = "cn-combobox-content cn-menu-target cn-menu-translucent cn-menu-translucent-aria group/combobox-content peer/menu @container/panel relative z-50 bg-popover";
"#;

        // 1. Default (solid) mode: strips cn-menu-target, cn-menu-translucent, cn-menu-translucent-aria
        let default_ctx = TransformContext::new(ComponentsJson::default(), "");
        let solid_out = transform_rust_source(src, &default_ctx).unwrap();
        assert!(solid_out.contains("group/combobox-content"), "got:\n{solid_out}");
        assert!(solid_out.contains("peer/menu"), "got:\n{solid_out}");
        assert!(solid_out.contains("@container/panel"), "got:\n{solid_out}");
        assert!(!solid_out.contains("cn-menu-translucent"), "got:\n{solid_out}");
        assert!(!solid_out.contains("cn-menu-translucent-aria"), "got:\n{solid_out}");
        assert!(!solid_out.contains("data-focused:bg-foreground/10"), "got:\n{solid_out}");

        // 2. InvertedTranslucent mode: preserves group/combobox-content, peer/menu, @container/panel
        //    and expands both TRANSLUCENT_CLASSES and TRANSLUCENT_ARIA_CLASSES
        let translucent_cfg = ComponentsJson {
            menu_color: MenuColor::InvertedTranslucent,
            ..Default::default()
        };
        let translucent_ctx = TransformContext::new(translucent_cfg, "");
        let trans_out = transform_rust_source(src, &translucent_ctx).unwrap();
        assert!(trans_out.contains("group/combobox-content"), "group/combobox-content dropped:\n{trans_out}");
        assert!(trans_out.contains("peer/menu"), "peer/menu dropped:\n{trans_out}");
        assert!(trans_out.contains("@container/panel"), "@container/panel dropped:\n{trans_out}");
        assert!(trans_out.contains("dark"), "dark missing:\n{trans_out}");
        assert!(trans_out.contains("bg-popover/70"), "translucent bg missing:\n{trans_out}");
        assert!(
            trans_out.contains("**:data-[slot$=-item]:data-focused:bg-foreground/10"),
            "cn-menu-translucent-aria expansion missing:\n{trans_out}"
        );
        assert!(!trans_out.contains("cn-menu-translucent"), "got:\n{trans_out}");
        assert!(!trans_out.contains("twm-marker-shield-"), "shield sentinel leaked:\n{trans_out}");
    }
}
