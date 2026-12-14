use std::collections::BTreeMap;
use std::fs;
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result};
use shadcn_dioxus_schema::{CssArrayItem, CssTree, CssValue, RegistryItemCssVars};

const IMPORT_TAILWINDCSS: &str = r#"@import "tailwindcss";"#;
const CUSTOM_VARIANT_DARK: &str = "@custom-variant dark (&:is(.dark *));";

/// Result of planning or applying a Tailwind v4 CSS file update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssUpdateReport {
    pub updated_content: String,
    pub changed: bool,
    pub written: bool,
}

/// Idempotently updates a Tailwind v4 CSS file with `css_vars` and `css_tree`.
///
/// Never clobbers unrelated user CSS rules or comments. Existing CSS variables are overwritten
/// only when `overwrite_vars == true` (e.g., for `registry:theme` or `registry:style` items).
pub fn update_css_file(
    css_path: &Path,
    css_vars: &RegistryItemCssVars,
    css_tree: &CssTree,
    overwrite_vars: bool,
    dry_run: bool,
) -> Result<CssUpdateReport> {
    let existing = if css_path.exists() {
        fs::read_to_string(css_path)
            .with_context(|| format!("failed to read CSS file {}", css_path.display()))?
    } else {
        String::new()
    };

    let updated_content = transform_css_content(&existing, css_vars, css_tree, overwrite_vars);
    let changed = updated_content != existing;
    let mut written = false;

    if changed && !dry_run {
        if let Some(parent) = css_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create directory {}", parent.display()))?;
        }
        fs::write(css_path, &updated_content)
            .with_context(|| format!("failed to write CSS file {}", css_path.display()))?;
        written = true;
    }

    Ok(CssUpdateReport {
        updated_content,
        changed,
        written,
    })
}

/// Pure transformation of Tailwind v4 CSS text with `css_vars` and `css_tree`.
pub fn transform_css_content(
    existing: &str,
    css_vars: &RegistryItemCssVars,
    css_tree: &CssTree,
    overwrite_vars: bool,
) -> String {
    let has_vars = css_vars.light.as_ref().is_some_and(|m| !m.is_empty())
        || css_vars.dark.as_ref().is_some_and(|m| !m.is_empty())
        || css_vars.theme.as_ref().is_some_and(|m| !m.is_empty());

    if !has_vars && css_tree.is_empty() {
        return existing.to_string();
    }

    let mut css = existing.to_string();

    if !has_tailwindcss_import(&css) {
        if css.is_empty() {
            css = format!("{IMPORT_TAILWINDCSS}\n");
        } else {
            css = format!("{IMPORT_TAILWINDCSS}\n{css}");
        }
    }

    if !css.contains("@custom-variant dark") {
        css = insert_after_last_at_rule(&css, "@import", CUSTOM_VARIANT_DARK);
    }

    if let Some(light) = &css_vars.light
        && !light.is_empty() {
            let normalized = normalize_var_map(light);
            css = upsert_block_declarations(&css, ":root", &normalized, overwrite_vars);
        }

    if let Some(dark) = &css_vars.dark
        && !dark.is_empty() {
            let normalized = normalize_var_map(dark);
            css = upsert_block_declarations(&css, ".dark", &normalized, overwrite_vars);
        }

    let mut theme_decls = BTreeMap::new();
    if let Some(theme) = &css_vars.theme {
        for (k, v) in normalize_var_map(theme) {
            theme_decls.insert(k, v);
        }
    }
    collect_auto_theme_mappings(css_vars, &mut theme_decls);
    if !theme_decls.is_empty() {
        css = upsert_block_declarations(&css, "@theme inline", &theme_decls, overwrite_vars);
    }

    for (key, value) in css_tree {
        css = apply_css_tree_entry(&css, key, value);
    }

    if !css.is_empty() && !css.ends_with('\n') {
        css.push('\n');
    }
    css
}

fn has_tailwindcss_import(css: &str) -> bool {
    css.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.starts_with("@import")
            && (trimmed.contains("\"tailwindcss\"") || trimmed.contains("'tailwindcss'"))
    })
}

fn normalize_var_map(raw: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (k, v) in raw {
        let name = normalize_var_name(k);
        let val = normalize_css_var_value(v);
        out.insert(name, val);
    }
    out
}

fn normalize_var_name(raw: &str) -> String {
    let trimmed = raw.trim();
    let with_prefix = if trimmed.starts_with("--") {
        trimmed.to_string()
    } else {
        format!("--{trimmed}")
    };
    if with_prefix == "--sidebar-background" {
        "--sidebar".to_string()
    } else {
        with_prefix
    }
}

fn normalize_css_var_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if is_bare_hsl_triplet(trimmed) {
        format!("hsl({trimmed})")
    } else {
        trimmed.to_string()
    }
}

/// Detects bare 3-chunk HSL strings like `"0 0% 100%"` or `"240 5.9% 10%"`.
fn is_bare_hsl_triplet(val: &str) -> bool {
    let parts: Vec<&str> = val.split_whitespace().collect();
    if parts.len() != 3 {
        return false;
    }
    let is_num = |s: &str| !s.is_empty() && s.parse::<f64>().is_ok();
    let is_pct = |s: &str| s.strip_suffix('%').is_some_and(is_num);
    is_num(parts[0]) && is_pct(parts[1]) && is_pct(parts[2])
}

fn collect_auto_theme_mappings(
    css_vars: &RegistryItemCssVars,
    theme_decls: &mut BTreeMap<String, String>,
) {
    let mut all_vars: BTreeMap<String, String> = BTreeMap::new();
    if let Some(light) = &css_vars.light {
        for (k, v) in light {
            all_vars.insert(normalize_var_name(k), normalize_css_var_value(v));
        }
    }
    if let Some(dark) = &css_vars.dark {
        for (k, v) in dark {
            all_vars
                .entry(normalize_var_name(k))
                .or_insert_with(|| normalize_css_var_value(v));
        }
    }

    for (var_name, val) in all_vars {
        let short = var_name.strip_prefix("--").unwrap_or(&var_name);
        if short == "radius" {
            for (k, v) in [
                ("--radius-sm", "calc(var(--radius) * 0.6)"),
                ("--radius-md", "calc(var(--radius) * 0.8)"),
                ("--radius-lg", "var(--radius)"),
                ("--radius-xl", "calc(var(--radius) * 1.4)"),
                ("--radius-2xl", "calc(var(--radius) * 1.8)"),
                ("--radius-3xl", "calc(var(--radius) * 2.2)"),
                ("--radius-4xl", "calc(var(--radius) * 2.6)"),
            ] {
                theme_decls
                    .entry(k.to_string())
                    .or_insert_with(|| v.to_string());
            }
            continue;
        }

        if looks_like_color_value(&val) {
            theme_decls
                .entry(format!("--color-{short}"))
                .or_insert_with(|| format!("var(--{short})"));
        } else {
            theme_decls
                .entry(format!("--{short}"))
                .or_insert_with(|| format!("var(--{short})"));
        }
    }
}

fn looks_like_color_value(val: &str) -> bool {
    let lower = val.trim().to_ascii_lowercase();
    lower.starts_with("oklch(")
        || lower.starts_with("oklab(")
        || lower.starts_with("hsl(")
        || lower.starts_with("hsla(")
        || lower.starts_with("rgb(")
        || lower.starts_with("rgba(")
        || lower.starts_with('#')
        || lower.starts_with("color(")
        || lower.starts_with("color-mix(")
}

fn apply_css_tree_entry(css: &str, key: &str, value: &CssValue) -> String {
    let trimmed_key = key.trim();

    if trimmed_key.starts_with("@import") {
        let stmt = format_at_statement(trimmed_key, value);
        if css.lines().any(|l| normalize_ws(l) == normalize_ws(&stmt)) {
            return css.to_string();
        }
        return insert_after_last_at_rule(css, "@import", &stmt);
    }

    if trimmed_key.starts_with("@plugin") {
        let stmt = format_at_statement(trimmed_key, value);
        let norm_stmt = normalize_quotes_and_ws(&stmt);
        if css
            .lines()
            .any(|l| normalize_quotes_and_ws(l) == norm_stmt)
        {
            return css.to_string();
        }
        if css.contains("@plugin") {
            return insert_after_last_at_rule(css, "@plugin", &stmt);
        }
        return insert_after_last_at_rule(css, "@import", &stmt);
    }

    if trimmed_key.starts_with("@keyframes") {
        let block = format_css_block(trimmed_key, value, 0);
        return upsert_keyframes(css, trimmed_key, &block);
    }

    match value {
        CssValue::String(s) => {
            if trimmed_key.starts_with('@') {
                let stmt = if s.is_empty() {
                    format!("{trimmed_key};")
                } else {
                    format!("{trimmed_key} {s};")
                };
                if css.lines().any(|l| normalize_ws(l) == normalize_ws(&stmt)) {
                    return css.to_string();
                }
                append_block(css, &stmt)
            } else {
                let mut map = BTreeMap::new();
                map.insert(trimmed_key.to_string(), s.clone());
                upsert_block_declarations(css, ":root", &map, true)
            }
        }
        CssValue::Map(entries) => upsert_css_map_block(css, trimmed_key, entries),
        CssValue::Array(items) => {
            let block = format_css_array_block(trimmed_key, items);
            if css.contains(&block) {
                css.to_string()
            } else {
                append_block(css, &block)
            }
        }
    }
}

fn format_at_statement(key: &str, value: &CssValue) -> String {
    match value {
        CssValue::String(s) if !s.trim().is_empty() => {
            let s = s.trim().trim_end_matches(';');
            format!("{key} {s};")
        }
        _ => {
            if key.ends_with(';') {
                key.to_string()
            } else {
                format!("{key};")
            }
        }
    }
}

fn upsert_keyframes(css: &str, keyframe_header: &str, rendered_block: &str) -> String {
    if let Some((open_idx, close_idx)) = find_top_level_block(css, "@theme inline") {
        let body = &css[open_idx + 1..close_idx];
        let indented = indent_block(rendered_block, 2);
        if let Some((kf_start, kf_end)) = find_block_span(body, keyframe_header) {
            let mut new_body = String::with_capacity(body.len() + indented.len());
            new_body.push_str(&body[..kf_start]);
            new_body.push_str(indented.trim_start());
            new_body.push_str(&body[kf_end..]);
            let mut out = String::with_capacity(css.len() + indented.len());
            out.push_str(&css[..open_idx + 1]);
            out.push_str(&new_body);
            out.push_str(&css[close_idx..]);
            return out;
        }

        let mut new_body = body.to_string();
        if !new_body.ends_with('\n') {
            new_body.push('\n');
        }
        new_body.push('\n');
        new_body.push_str(&indented);
        if !new_body.ends_with('\n') {
            new_body.push('\n');
        }
        let mut out = String::with_capacity(css.len() + indented.len() + 2);
        out.push_str(&css[..open_idx + 1]);
        out.push_str(&new_body);
        out.push_str(&css[close_idx..]);
        return out;
    }

    if let Some((kf_start, kf_end)) = find_block_span(css, keyframe_header) {
        let mut out = String::with_capacity(css.len() + rendered_block.len());
        out.push_str(&css[..kf_start]);
        out.push_str(rendered_block);
        out.push_str(&css[kf_end..]);
        return out;
    }

    append_block(css, rendered_block)
}

fn upsert_css_map_block(css: &str, selector: &str, entries: &BTreeMap<String, CssValue>) -> String {
    let mut scalar_decls: BTreeMap<String, String> = BTreeMap::new();
    let mut nested_blocks: Vec<(String, &CssValue)> = Vec::new();

    for (k, v) in entries {
        match v {
            CssValue::String(s) => {
                scalar_decls.insert(k.clone(), s.clone());
            }
            _ => nested_blocks.push((k.clone(), v)),
        }
    }

    let mut out = css.to_string();
    if !scalar_decls.is_empty() {
        out = upsert_block_declarations(&out, selector, &scalar_decls, true);
    }

    if !nested_blocks.is_empty() {
        if find_top_level_block(&out, selector).is_none() {
            out = append_block(&out, &format!("{selector} {{\n}}"));
        }
        if let Some((open_idx, close_idx)) = find_top_level_block(&out, selector) {
            let mut body = out[open_idx + 1..close_idx].to_string();
            for (nested_sel, nested_val) in nested_blocks {
                let rendered = format_css_block(&nested_sel, nested_val, 2);
                if let Some((s, e)) = find_block_span(&body, &nested_sel) {
                    body.replace_range(s..e, rendered.trim_start());
                } else {
                    if !body.ends_with('\n') {
                        body.push('\n');
                    }
                    body.push_str(&rendered);
                    if !body.ends_with('\n') {
                        body.push('\n');
                    }
                }
            }
            out.replace_range(open_idx + 1..close_idx, &body);
        }
    }

    out
}

pub(crate) fn upsert_block_declarations(
    css: &str,
    selector: &str,
    decls: &BTreeMap<String, String>,
    overwrite_existing: bool,
) -> String {
    if decls.is_empty() {
        return css.to_string();
    }

    if let Some((open_idx, close_idx)) = find_top_level_block(css, selector) {
        let mut body = css[open_idx + 1..close_idx].to_string();
        for (prop, val) in decls {
            if prop.trim() == "@apply" {
                body = upsert_apply_in_body(&body, val);
                continue;
            }
            if let Some(val_range) = find_declaration_value_range(&body, prop) {
                if overwrite_existing {
                    body.replace_range(val_range, val);
                }
            } else {
                if !body.is_empty() && !body.ends_with('\n') {
                    body.push('\n');
                }
                body.push_str(&format!("  {prop}: {val};\n"));
            }
        }
        let mut out = String::with_capacity(css.len() + body.len());
        out.push_str(&css[..open_idx + 1]);
        out.push_str(&body);
        out.push_str(&css[close_idx..]);
        return out;
    }

    let mut block = String::new();
    block.push_str(selector);
    block.push_str(" {\n");
    for (prop, val) in decls {
        if prop.trim() == "@apply" {
            block.push_str(&format!("  @apply {val};\n"));
        } else {
            block.push_str(&format!("  {prop}: {val};\n"));
        }
    }
    block.push('}');
    append_block(css, &block)
}

fn upsert_apply_in_body(body: &str, incoming_classes: &str) -> String {
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    for line in &mut lines {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("@apply ") {
            let existing = rest.trim_end_matches(';').trim();
            let merged = tw_merge::merge::tw_merge_slice(&[existing, incoming_classes]);
            let indent_len = line.len() - line.trim_start().len();
            let indent = &line[..indent_len];
            *line = format!("{indent}@apply {merged};");
            let mut rebuilt = lines.join("\n");
            if body.ends_with('\n') {
                rebuilt.push('\n');
            }
            return rebuilt;
        }
    }

    let mut out = body.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!("  @apply {incoming_classes};\n"));
    out
}

fn find_declaration_value_range(body: &str, prop: &str) -> Option<Range<usize>> {
    let mut offset = 0;
    let mut brace_depth: usize = 0;

    for line in body.split_inclusive('\n') {
        let line_len = line.len();
        let trimmed = line.trim();
        if brace_depth == 0 && !trimmed.starts_with("/*") && !trimmed.starts_with("//")
            && let Some(colon_rel) = line.find(':') {
                let lhs = line[..colon_rel].trim();
                if lhs == prop {
                    let after_colon = &line[colon_rel + 1..];
                    let semi_rel = after_colon.find(';').unwrap_or(after_colon.len());
                    let raw_val = &after_colon[..semi_rel];
                    let leading_ws = raw_val.len() - raw_val.trim_start().len();
                    let trimmed_val = raw_val.trim();
                    let start = offset + colon_rel + 1 + leading_ws;
                    let end = start + trimmed_val.len();
                    return Some(start..end);
                }
            }
        for b in line.bytes() {
            if b == b'{' {
                brace_depth += 1;
            } else if b == b'}' {
                brace_depth = brace_depth.saturating_sub(1);
            }
        }
        offset += line_len;
    }

    None
}

fn find_top_level_block(css: &str, target_header: &str) -> Option<(usize, usize)> {
    let target_norm = normalize_ws(target_header);
    let bytes = css.as_bytes();
    let mut i = 0;
    let mut stmt_start = 0;

    while i < bytes.len() {
        i = skip_ws_and_comments(css, i);
        if i >= bytes.len() {
            break;
        }
        stmt_start = i;

        let mut quote: Option<u8> = None;
        while i < bytes.len() {
            let b = bytes[i];
            if let Some(q) = quote {
                if b == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                i = skip_block_comment(css, i);
                continue;
            }
            if b == b'\'' || b == b'"' {
                quote = Some(b);
                i += 1;
                continue;
            }
            if b == b';' {
                i += 1;
                break;
            }
            if b == b'{' {
                let header = css[stmt_start..i].trim();
                let close = find_matching_brace(css, i)?;
                if normalize_ws(header) == target_norm {
                    return Some((i, close));
                }
                i = close + 1;
                break;
            }
            i += 1;
        }
    }

    let _ = stmt_start;
    None
}

fn find_block_span(css: &str, target_header: &str) -> Option<(usize, usize)> {
    let target_norm = normalize_ws(target_header);
    let bytes = css.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        i = skip_ws_and_comments(css, i);
        if i >= bytes.len() {
            break;
        }
        let stmt_start = i;
        let mut quote: Option<u8> = None;
        while i < bytes.len() {
            let b = bytes[i];
            if let Some(q) = quote {
                if b == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if b == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                i = skip_block_comment(css, i);
                continue;
            }
            if b == b'\'' || b == b'"' {
                quote = Some(b);
                i += 1;
                continue;
            }
            if b == b';' {
                i += 1;
                break;
            }
            if b == b'{' {
                let header = css[stmt_start..i].trim();
                let close = find_matching_brace(css, i)?;
                if normalize_ws(header) == target_norm {
                    return Some((stmt_start, close + 1));
                }
                i = close + 1;
                break;
            }
            i += 1;
        }
    }

    None
}

fn skip_ws_and_comments(s: &str, mut i: usize) -> usize {
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i = skip_block_comment(s, i);
        } else {
            break;
        }
    }
    i
}

fn skip_block_comment(s: &str, start: usize) -> usize {
    let bytes = s.as_bytes();
    let mut i = start + 2;
    while i + 1 < bytes.len() {
        if bytes[i] == b'*' && bytes[i + 1] == b'/' {
            return i + 2;
        }
        i += 1;
    }
    bytes.len()
}

fn find_matching_brace(s: &str, open_idx: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = open_idx + 1;
    let mut depth: usize = 1;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i = skip_block_comment(s, i);
            continue;
        }
        if b == b'\'' || b == b'"' {
            quote = Some(b);
            i += 1;
            continue;
        }
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn insert_after_last_at_rule(css: &str, prefix: &str, line_to_insert: &str) -> String {
    let mut last_end: Option<usize> = None;
    let mut offset = 0;

    for line in css.split_inclusive('\n') {
        if line.trim_start().starts_with(prefix) {
            last_end = Some(offset + line.len());
        }
        offset += line.len();
    }

    if let Some(idx) = last_end {
        let mut out = String::with_capacity(css.len() + line_to_insert.len() + 2);
        out.push_str(&css[..idx]);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(line_to_insert);
        out.push('\n');
        out.push_str(&css[idx..]);
        out
    } else if css.trim().is_empty() {
        format!("{line_to_insert}\n")
    } else {
        format!("{line_to_insert}\n\n{css}")
    }
}

fn append_block(css: &str, block: &str) -> String {
    if css.trim().is_empty() {
        return format!("{block}\n");
    }
    let mut out = css.trim_end().to_string();
    out.push_str("\n\n");
    out.push_str(block);
    out.push('\n');
    out
}

fn format_css_block(header: &str, value: &CssValue, indent: usize) -> String {
    let pad = " ".repeat(indent);
    match value {
        CssValue::String(s) => format!("{pad}{header}: {s};"),
        CssValue::Map(map) => {
            let mut out = format!("{pad}{header} {{\n");
            for (k, v) in map {
                match v {
                    CssValue::String(s) => {
                        if k.trim() == "@apply" {
                            out.push_str(&format!("{pad}  @apply {s};\n"));
                        } else {
                            out.push_str(&format!("{pad}  {k}: {s};\n"));
                        }
                    }
                    _ => {
                        out.push_str(&format_css_block(k, v, indent + 2));
                        out.push('\n');
                    }
                }
            }
            out.push_str(&format!("{pad}}}"));
            out
        }
        CssValue::Array(items) => indent_block(&format_css_array_block(header, items), indent),
    }
}

fn format_css_array_block(header: &str, items: &[CssArrayItem]) -> String {
    let mut out = format!("{header} {{\n");
    for item in items {
        match item {
            CssArrayItem::String(s) => out.push_str(&format!("  {s};\n")),
            CssArrayItem::Map(m) => {
                for (k, v) in m {
                    out.push_str(&format!("  {k}: {v};\n"));
                }
            }
        }
    }
    out.push('}');
    out
}

fn indent_block(block: &str, spaces: usize) -> String {
    if spaces == 0 {
        return block.to_string();
    }
    let pad = " ".repeat(spaces);
    block
        .lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{pad}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_quotes_and_ws(s: &str) -> String {
    normalize_ws(&s.replace('\'', "\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn updates_tailwind_v4_css_idempotently_and_preserves_user_rules() {
        let dir = TempDir::new().unwrap();
        let css_path = dir.path().join("input.css");

        let initial = r#"@import "tailwindcss";

/* User custom rule must survive */
.my-custom-banner {
  color: rebeccapurple;
}

:root {
  --background: oklch(0.99 0 0);
}
"#;
        fs::write(&css_path, initial).unwrap();

        let css_vars = RegistryItemCssVars {
            theme: Some(BTreeMap::from([(
                "--font-heading".to_string(),
                "var(--font-sans)".to_string(),
            )])),
            light: Some(BTreeMap::from([
                ("--background".to_string(), "0 0% 100%".to_string()),
                ("--primary".to_string(), "240 5.9% 10%".to_string()),
                ("--sidebar-background".to_string(), "oklch(0.98 0 0)".to_string()),
                ("--radius".to_string(), "0.625rem".to_string()),
            ])),
            dark: Some(BTreeMap::from([(
                "--primary".to_string(),
                "0 0% 98%".to_string(),
            )])),
        };

        let mut css_tree = CssTree::new();
        css_tree.insert(
            "@utility no-scrollbar".to_string(),
            CssValue::Map(BTreeMap::from([(
                "scrollbar-width".to_string(),
                CssValue::String("none".to_string()),
            )])),
        );
        css_tree.insert(
            "@keyframes pulse-soft".to_string(),
            CssValue::Map(BTreeMap::from([(
                "0%, 100%".to_string(),
                CssValue::Map(BTreeMap::from([(
                    "opacity".to_string(),
                    CssValue::String("1".to_string()),
                )])),
            )])),
        );

        // overwrite_vars = false preserves existing --background
        let report = update_css_file(&css_path, &css_vars, &css_tree, false, false).unwrap();
        assert!(report.changed);
        assert!(report.written);

        let content = fs::read_to_string(&css_path).unwrap();
        assert!(content.contains("@custom-variant dark (&:is(.dark *));"));
        assert!(content.contains(".my-custom-banner"));
        assert!(content.contains("color: rebeccapurple;"));
        assert!(content.contains("--background: oklch(0.99 0 0);"));
        assert!(content.contains("--primary: hsl(240 5.9% 10%);"));
        assert!(content.contains("--sidebar: oklch(0.98 0 0);"));
        assert!(content.contains("--radius-sm: calc(var(--radius) * 0.6);"));
        assert!(content.contains("--color-primary: var(--primary);"));
        assert!(content.contains("@utility no-scrollbar"));
        assert!(content.contains("@keyframes pulse-soft"));

        // Re-running with identical inputs is idempotent
        let rerun = update_css_file(&css_path, &css_vars, &css_tree, false, false).unwrap();
        assert!(!rerun.changed);
        assert!(!rerun.written);

        // overwrite_vars = true updates existing --background
        let overwrite = update_css_file(&css_path, &css_vars, &css_tree, true, false).unwrap();
        assert!(overwrite.changed);
        assert!(overwrite.updated_content.contains("--background: hsl(0 0% 100%);"));
    }

    #[test]
    fn prepends_tailwindcss_import_when_absent_and_respects_single_quotes() {
        let dir = TempDir::new().unwrap();
        let css_path = dir.path().join("main.css");
        fs::write(&css_path, "body {\n  color: #fff;\n}\n").unwrap();

        let css_vars = RegistryItemCssVars {
            light: Some(BTreeMap::from([(
                "--background".to_string(),
                "oklch(1 0 0)".to_string(),
            )])),
            ..Default::default()
        };

        let report =
            update_css_file(&css_path, &css_vars, &CssTree::new(), false, false).unwrap();
        assert!(report.changed);
        assert!(report.written);

        let content = fs::read_to_string(&css_path).unwrap();
        assert!(
            content.starts_with("@import \"tailwindcss\";\n"),
            "expected leading @import \"tailwindcss\"; in:\n{content}"
        );
        let import_pos = content.find("@import \"tailwindcss\";").unwrap();
        let variant_pos = content.find("@custom-variant dark").unwrap();
        let root_pos = content.find(":root").unwrap();
        let theme_pos = content.find("@theme inline").unwrap();
        assert!(import_pos < variant_pos);
        assert!(variant_pos < root_pos);
        assert!(root_pos < theme_pos);
        assert!(content.contains("body {\n  color: #fff;\n}"));

        // Single-quoted @import 'tailwindcss'; is preserved without duplication
        let single_quote_path = dir.path().join("single.css");
        fs::write(&single_quote_path, "@import 'tailwindcss';\n\nbody { margin: 0; }\n").unwrap();
        let sq_report =
            update_css_file(&single_quote_path, &css_vars, &CssTree::new(), false, false).unwrap();
        assert!(sq_report.changed);
        assert!(!sq_report.updated_content.contains("@import \"tailwindcss\";"));
        assert_eq!(sq_report.updated_content.matches("@import 'tailwindcss';").count(), 1);
    }
}
