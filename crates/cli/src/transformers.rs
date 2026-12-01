use std::collections::BTreeSet;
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
/// 2. `transform_menu`
/// 3. `transform_font`
/// 4. `transform_cleanup`
pub fn transform_rust_source(source: &str, ctx: &TransformContext) -> Result<String> {
    let after_imports = transform_imports(source, &ctx.config)?;
    transform_class_literals(&after_imports, ctx)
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
// Passes 2-4: transform_menu -> transform_font -> transform_cleanup
// ---------------------------------------------------------------------------

fn transform_class_literals(source: &str, ctx: &TransformContext) -> Result<String> {
    let file =
        syn::parse_file(source).context("failed to parse Rust source for class literal transform")?;

    let mut collector = LiteralCollector::default();
    collector.visit_file(&file);

    let mut seen_ranges: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();

    for (range, value) in collector.literals {
        if !seen_ranges.insert((range.start, range.end)) {
            continue;
        }
        if !contains_cn_token(&value) {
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
struct LiteralCollector {
    literals: Vec<(Range<usize>, String)>,
}

impl LiteralCollector {
    fn record(&mut self, range: Range<usize>, value: String) {
        self.literals.push((range, value));
    }

    fn visit_token_stream(&mut self, stream: TokenStream) {
        let mut iter = stream.into_iter().peekable();
        while let Some(tt) = iter.next() {
            match tt {
                TokenTree::Punct(ref p) if p.as_char() == '#' => {
                    if matches!(iter.peek(), Some(TokenTree::Punct(p2)) if p2.as_char() == '!') {
                        let _ = iter.next();
                    }
                    if matches!(
                        iter.peek(),
                        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket
                    ) {
                        let _ = iter.next();
                    }
                }
                TokenTree::Group(group) => {
                    self.visit_token_stream(group.stream());
                }
                TokenTree::Literal(lit) => {
                    let raw = lit.to_string();
                    if is_rust_string_literal_syntax(&raw) {
                        if let Ok(lit_str) = syn::parse_str::<syn::LitStr>(&raw) {
                            self.record(lit.span().byte_range(), lit_str.value());
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for LiteralCollector {
    fn visit_attribute(&mut self, _attr: &'ast syn::Attribute) {
        // Never mutate attribute literals (`#[doc = ...]`, `#[cfg(...)]`, `#[props(...)]`).
    }

    fn visit_lit_str(&mut self, lit_str: &'ast syn::LitStr) {
        self.record(lit_str.span().byte_range(), lit_str.value());
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.visit_token_stream(mac.tokens.clone());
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
enum FormatSegment<'a> {
    Static(&'a str),
    Interpolation(&'a str),
}

fn split_format_segments(input: &str) -> Vec<FormatSegment<'_>> {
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
    let mut out = String::with_capacity(value.len());

    for (idx, seg) in segments.iter().enumerate() {
        match seg {
            FormatSegment::Interpolation(expr) => out.push_str(expr),
            FormatSegment::Static(static_part) => {
                if !contains_cn_token(static_part) {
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
            other if is_plain_cn_class(other) => {
                // transform_cleanup: strip all remaining cn-* tokens (e.g. cn-logical-sides, cn-rtl-flip)
            }
            other => {
                tokens.push(other);
            }
        }
    }

    let joined = tokens.join(" ");
    if saw_translucent && is_translucent {
        if joined.is_empty() {
            tw_merge::merge::tw_merge_slice(&[TRANSLUCENT_CLASSES])
        } else {
            tw_merge::merge::tw_merge_slice(&[joined.as_str(), TRANSLUCENT_CLASSES])
        }
    } else {
        joined
    }
}

fn apply_byte_edits(source: &str, mut edits: Vec<(Range<usize>, String)>) -> Result<String> {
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

fn encode_rust_string_literal(orig_literal: &str, new_value: &str) -> String {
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
}
