use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::config::kebab_to_snake_case;

/// Record of a single `mod.rs` or crate-root (`main.rs`/`lib.rs`) module declaration update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModUpdate {
    pub mod_file: PathBuf,
    pub module_name: String,
    pub created: bool,
    pub written: bool,
}

/// Determines the top-level Rust module identifier under `src_root` for `written_rs_path`.
///
/// Examples:
/// - `src/components/ui/button.rs` -> `Some("components")`
/// - `src/lib/utils.rs` -> `Some("lib")`
/// - `src/utils.rs` -> `Some("utils")`
/// - `src/hooks/use_mobile.rs` -> `Some("hooks")`
/// - `src/main.rs` / `src/lib.rs` / `src/mod.rs` / non-`.rs` / outside `src_root` -> `None`
pub fn top_level_mod_name(src_root: &Path, written_rs_path: &Path) -> Option<String> {
    if written_rs_path.extension().and_then(|e| e.to_str()) != Some("rs") {
        return None;
    }

    let stem = written_rs_path.file_stem().and_then(|s| s.to_str())?;
    if matches!(stem, "mod" | "lib" | "main") {
        return None;
    }

    let rel = written_rs_path.strip_prefix(src_root).ok()?;
    let mut normals = rel.components().filter_map(|c| match c {
        Component::Normal(seg) => seg.to_str(),
        _ => None,
    });
    let first = normals.next()?;
    let has_more = normals.next().is_some();

    let raw_name = if has_more {
        first
    } else {
        first.strip_suffix(".rs").unwrap_or(first)
    };
    let ident = kebab_to_snake_case(raw_name);
    if ident.is_empty() {
        None
    } else {
        Some(ident)
    }
}

/// Idempotently wires `pub mod <top_level_mod>;` into `src/lib.rs` (if present) or
/// `mod <top_level_mod>;` into `src/main.rs` (if present), inserting after leading `//!`
/// inner doc comments and `#![...]` inner attributes while preserving all existing user code.
///
/// Returns an explicit `E0761` error when `src/lib.rs` exists and `top_level_mod == "lib"`.
/// Returns `Ok(None)` when neither `src/lib.rs` nor `src/main.rs` exists or the module is
/// already declared.
pub fn ensure_crate_root_mod(
    src_root: &Path,
    top_level_mod: &str,
    dry_run: bool,
) -> Result<Option<ModUpdate>> {
    let module_name = kebab_to_snake_case(top_level_mod.trim());
    if module_name.is_empty() || matches!(module_name.as_str(), "mod" | "main") {
        return Ok(None);
    }

    let lib_rs = src_root.join("lib.rs");
    let main_rs = src_root.join("main.rs");

    let (root_file, declaration) = if lib_rs.exists() {
        if module_name == "lib" {
            bail!(
                "cannot declare `pub mod lib;` in {} because Rust rejects `src/lib.rs` alongside `src/lib/mod.rs` (E0761); set `aliases.utils = \"crate::utils\"` in components.json",
                lib_rs.display()
            );
        }
        (lib_rs, format!("pub mod {module_name};"))
    } else if main_rs.exists() {
        (main_rs, format!("mod {module_name};"))
    } else {
        return Ok(None);
    };

    let existing = fs::read_to_string(&root_file)
        .with_context(|| format!("failed to read {}", root_file.display()))?;

    if has_mod_declaration(&existing, &module_name) {
        return Ok(None);
    }

    let next_content = insert_crate_root_mod(&existing, &declaration);
    let mut written = false;
    if !dry_run {
        fs::write(&root_file, next_content)
            .with_context(|| format!("failed to write {}", root_file.display()))?;
        written = true;
    }

    Ok(Some(ModUpdate {
        mod_file: root_file,
        module_name,
        created: false,
        written,
    }))
}

/// Walks parent directories from `written_rs_path` up to `src_root`, creating or idempotently
/// appending `pub mod <snake_case>;` in each `mod.rs` without duplicates (`DEC-A3-03`),
/// emitting `#[allow(non_snake_case)] pub use <snake_case> as <PascalName>;` for compound
/// UI component files in the leaf `ui` directory (`T2-DEC-02`), and wiring the top-level
/// module into `src/lib.rs` or `src/main.rs` when present (`DEC-CLI-04`).
///
/// Never creates `src/mod.rs`.
pub fn ensure_mod_declarations(
    project_root: &Path,
    src_root: &Path,
    written_rs_path: &Path,
    dry_run: bool,
) -> Result<Vec<ModUpdate>> {
    ensure_mod_declarations_with_ui_dir(project_root, src_root, None, written_rs_path, dry_run)
}

/// Same as [`ensure_mod_declarations`], matching the leaf directory against an explicit
/// configured `ui_dir` (e.g. `paths.ui`) when provided, falling back to `dir.file_name() == Some("ui")`.
pub fn ensure_mod_declarations_with_ui_dir(
    _project_root: &Path,
    src_root: &Path,
    ui_dir: Option<&Path>,
    written_rs_path: &Path,
    dry_run: bool,
) -> Result<Vec<ModUpdate>> {
    if written_rs_path.extension().and_then(|e| e.to_str()) != Some("rs") {
        return Ok(Vec::new());
    }

    let Some(stem) = written_rs_path.file_stem().and_then(|s| s.to_str()) else {
        return Ok(Vec::new());
    };
    if matches!(stem, "mod" | "lib" | "main") {
        return Ok(Vec::new());
    }

    let top_level = top_level_mod_name(src_root, written_rs_path);
    if let Some(ref top_mod) = top_level
        && top_mod == "lib"
        && src_root.join("lib.rs").exists()
    {
        // Fail fast before writing `src/lib/mod.rs` to avoid creating an E0761 collision on disk.
        let _ = ensure_crate_root_mod(src_root, top_mod, true)?;
    }

    let leaf_dir = written_rs_path.parent();
    let is_leaf_ui = leaf_dir.is_some_and(|parent| match ui_dir {
        Some(configured) => parent == configured,
        None => parent.file_name().and_then(|n| n.to_str()) == Some("ui"),
    });
    let leaf_mod_name = kebab_to_snake_case(stem);
    let pascal_alias = if is_leaf_ui
        && let Ok(src) = fs::read_to_string(written_rs_path)
        && is_compound_component_source(&src)
    {
        Some(snake_to_pascal_namespace(&leaf_mod_name))
    } else {
        None
    };

    let mut updates = Vec::new();
    let mut child_mod = leaf_mod_name;
    let mut current_dir = leaf_dir;

    while let Some(dir) = current_dir {
        if dir == src_root || !dir.starts_with(src_root) {
            break;
        }

        let mod_file = dir.join("mod.rs");
        let existing = if mod_file.exists() {
            fs::read_to_string(&mod_file)
                .with_context(|| format!("failed to read {}", mod_file.display()))?
        } else {
            String::new()
        };

        let is_leaf_dir = leaf_dir.is_some_and(|p| p == dir);
        let need_mod = !has_mod_declaration(&existing, &child_mod);
        let need_alias = is_leaf_dir
            && pascal_alias
                .as_deref()
                .is_some_and(|alias| !has_namespace_alias(&existing, alias));

        if need_mod || need_alias {
            let created = !mod_file.exists();
            let mut next_content = existing;
            if need_mod {
                if !next_content.is_empty() && !next_content.ends_with('\n') {
                    next_content.push('\n');
                }
                next_content.push_str(&format!("pub mod {child_mod};\n"));
            }
            if need_alias && let Some(ref alias) = pascal_alias {
                if !next_content.is_empty() && !next_content.ends_with('\n') {
                    next_content.push('\n');
                }
                next_content.push_str(&format!(
                    "#[allow(non_snake_case)] pub use {child_mod} as {alias};\n"
                ));
            }

            let mut written = false;
            if !dry_run {
                fs::create_dir_all(dir)
                    .with_context(|| format!("failed to create directory {}", dir.display()))?;
                fs::write(&mod_file, next_content)
                    .with_context(|| format!("failed to write {}", mod_file.display()))?;
                written = true;
            }

            updates.push(ModUpdate {
                mod_file,
                module_name: child_mod.clone(),
                created,
                written,
            });
        }

        let Some(dir_name) = dir.file_name().and_then(|n| n.to_str()) else {
            break;
        };
        child_mod = kebab_to_snake_case(dir_name);
        current_dir = dir.parent();
    }

    if let Some(top_mod) = top_level
        && let Some(root_update) = ensure_crate_root_mod(src_root, &top_mod, dry_run)?
    {
        updates.push(root_update);
    }

    Ok(updates)
}

fn is_compound_component_source(source: &str) -> bool {
    let Ok(file) = syn::parse_file(source) else {
        return false;
    };
    let component_count = file
        .items
        .iter()
        .filter(|item| match item {
            syn::Item::Fn(item_fn) => {
                matches!(item_fn.vis, syn::Visibility::Public(_))
                    && item_fn
                        .attrs
                        .iter()
                        .any(|attr| attr.path().is_ident("component"))
            }
            _ => false,
        })
        .count();
    component_count >= 2
}

fn snake_to_pascal_namespace(snake: &str) -> String {
    if snake == "input_otp" {
        return "InputOTP".to_string();
    }
    let mut out = String::with_capacity(snake.len());
    for part in snake.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn use_tree_renames_to(tree: &syn::UseTree, pascal_name: &str) -> bool {
    match tree {
        syn::UseTree::Rename(rename) => rename.rename == pascal_name,
        syn::UseTree::Path(path) => use_tree_renames_to(&path.tree, pascal_name),
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .any(|item| use_tree_renames_to(item, pascal_name)),
        _ => false,
    }
}

fn has_namespace_alias(content: &str, pascal_name: &str) -> bool {
    if let Ok(file) = syn::parse_file(content) {
        return file.items.iter().any(|item| match item {
            syn::Item::Use(item_use) => use_tree_renames_to(&item_use.tree, pascal_name),
            _ => false,
        });
    }
    content.contains(&format!(" as {pascal_name};"))
}

fn has_mod_declaration(content: &str, module_name: &str) -> bool {
    if let Ok(file) = syn::parse_file(content) {
        return file.items.iter().any(|item| match item {
            syn::Item::Mod(item_mod) => item_mod.ident == module_name,
            _ => false,
        });
    }

    let target_pub = format!("pub mod {module_name};");
    let target_priv = format!("mod {module_name};");
    let target_suffix = format!(" mod {module_name};");
    let target_inline_pub = format!("pub mod {module_name} {{");
    let target_inline_priv = format!("mod {module_name} {{");
    let target_inline_suffix = format!(" mod {module_name} {{");

    content.lines().any(|line| {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            return false;
        }
        let code = trimmed.split("//").next().unwrap_or(trimmed).trim();
        code == target_pub
            || code == target_priv
            || code.ends_with(&target_suffix)
            || code.starts_with(&target_inline_pub)
            || code.starts_with(&target_inline_priv)
            || code.contains(&target_inline_suffix)
    })
}

fn insert_crate_root_mod(existing: &str, declaration: &str) -> String {
    let insert_at = find_crate_root_insert_offset(existing);
    let prefix = &existing[..insert_at];
    let rest = existing[insert_at..].trim_start_matches(['\r', '\n']);

    if prefix.is_empty() {
        if rest.is_empty() {
            format!("{declaration}\n")
        } else if starts_with_mod_decl(rest) {
            format!("{declaration}\n{rest}")
        } else {
            format!("{declaration}\n\n{rest}")
        }
    } else {
        let mut out = String::with_capacity(existing.len() + declaration.len() + 4);
        out.push_str(prefix);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(declaration);
        out.push('\n');
        if !rest.is_empty() {
            if !starts_with_mod_decl(rest) {
                out.push('\n');
            }
            out.push_str(rest);
        }
        out
    }
}

fn starts_with_mod_decl(rest: &str) -> bool {
    let trimmed = rest.trim_start();
    trimmed.starts_with("mod ")
        || trimmed.starts_with("pub mod ")
        || (trimmed.starts_with("pub(") && trimmed.contains(") mod "))
}

fn find_crate_root_insert_offset(content: &str) -> usize {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut insert_offset = 0usize;

    while i < len {
        // Skip whitespace
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }

        // Inner line doc comment `//!`
        if bytes[i..].starts_with(b"//!") {
            i = skip_to_eol(bytes, i);
            insert_offset = i;
            continue;
        }

        // Outer line doc comment `///` (not `////`) -> stop before it
        if bytes[i..].starts_with(b"///") && !bytes[i..].starts_with(b"////") {
            break;
        }

        // Plain line comment `//`
        if bytes[i..].starts_with(b"//") {
            let after_line = skip_to_eol(bytes, i);
            i = after_line;
            if has_blank_line_ahead(bytes, i) {
                insert_offset = after_line;
            }
            continue;
        }

        // Inner block doc comment `/*! ... */`
        if bytes[i..].starts_with(b"/*!") {
            let after_comment = skip_block_comment(bytes, i);
            let after_nl = skip_trailing_line_end(bytes, after_comment);
            i = after_nl;
            insert_offset = after_nl;
            continue;
        }

        // Outer block doc comment `/** ... */` (excluding empty `/**/` and `/***`) -> stop before it
        if bytes[i..].starts_with(b"/**")
            && !bytes[i..].starts_with(b"/**/")
            && !bytes[i..].starts_with(b"/***")
        {
            break;
        }

        // Plain block comment `/* ... */`
        if bytes[i..].starts_with(b"/*") {
            let after_comment = skip_block_comment(bytes, i);
            let after_nl = skip_trailing_line_end(bytes, after_comment);
            i = after_nl;
            if has_blank_line_ahead(bytes, i) {
                insert_offset = after_nl;
            }
            continue;
        }

        // Inner attribute `#![...]` (including multiline)
        if bytes[i..].starts_with(b"#![") {
            let after_attr = skip_inner_attribute(bytes, i);
            let after_nl = skip_trailing_line_end(bytes, after_attr);
            i = after_nl;
            insert_offset = after_nl;
            continue;
        }

        break;
    }

    insert_offset
}

fn skip_to_eol(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            return i + 1;
        }
        i += 1;
    }
    i
}

fn skip_trailing_line_end(bytes: &[u8], mut i: usize) -> usize {
    let start = i;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t' || bytes[i] == b'\r') {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'\n' {
        i + 1
    } else {
        start
    }
}

fn has_blank_line_ahead(bytes: &[u8], mut i: usize) -> bool {
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t' || bytes[i] == b'\r') {
        i += 1;
    }
    i < bytes.len() && bytes[i] == b'\n'
}

fn skip_block_comment(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 2;
    let mut depth = 1usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'/' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }
    bytes.len()
}

fn skip_inner_attribute(bytes: &[u8], start: usize) -> usize {
    // `start` points to `#![`
    let mut i = start + 3;
    let mut bracket_depth = 1usize;

    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            i = skip_to_eol(bytes, i);
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            i = skip_block_comment(bytes, i);
            continue;
        }
        // Raw string literal `r"..."` or `r#"..."#`
        if bytes[i] == b'r' {
            if let Some(after_raw) = try_skip_raw_string(bytes, i) {
                i = after_raw;
                continue;
            }
        }
        // Normal string literal `"..."`
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        // Char literal `'['` / `']'` / `'\''`
        if bytes[i] == b'\'' {
            if i + 3 < bytes.len() && bytes[i + 1] == b'\\' && bytes[i + 3] == b'\'' {
                i += 4;
                continue;
            }
            if i + 2 < bytes.len() && bytes[i + 1] != b'\'' && bytes[i + 2] == b'\'' {
                i += 3;
                continue;
            }
        }

        match bytes[i] {
            b'[' => bracket_depth += 1,
            b']' => {
                bracket_depth -= 1;
                if bracket_depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    bytes.len()
}

fn try_skip_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    let mut j = start + 1;
    let mut hashes = 0usize;
    while j < bytes.len() && bytes[j] == b'#' {
        hashes += 1;
        j += 1;
    }
    if j >= bytes.len() || bytes[j] != b'"' {
        return None;
    }
    j += 1;
    while j < bytes.len() {
        if bytes[j] == b'"' {
            let mut k = j + 1;
            let mut matched = 0usize;
            while matched < hashes && k < bytes.len() && bytes[k] == b'#' {
                matched += 1;
                k += 1;
            }
            if matched == hashes {
                return Some(k);
            }
        }
        j += 1;
    }
    Some(bytes.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn creates_parent_mod_chain_idempotently_and_stops_at_src_root() {
        let dir = TempDir::new().unwrap();
        let src_root = dir.path().join("src");
        let target = src_root.join("components/ui/button_group.rs");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, "pub fn ButtonGroup() {}\n").unwrap();

        // Dry run creates nothing
        let dry = ensure_mod_declarations(dir.path(), &src_root, &target, true).unwrap();
        assert_eq!(dry.len(), 2);
        assert!(!src_root.join("components/ui/mod.rs").exists());

        // Real run creates ui/mod.rs and components/mod.rs, never src/mod.rs
        let updates = ensure_mod_declarations(dir.path(), &src_root, &target, false).unwrap();
        assert_eq!(updates.len(), 2);
        assert_eq!(
            fs::read_to_string(src_root.join("components/ui/mod.rs")).unwrap(),
            "pub mod button_group;\n"
        );
        assert_eq!(
            fs::read_to_string(src_root.join("components/mod.rs")).unwrap(),
            "pub mod ui;\n"
        );
        assert!(!src_root.join("mod.rs").exists());

        // Re-running is strictly idempotent (zero duplicate declarations)
        let rerun = ensure_mod_declarations(dir.path(), &src_root, &target, false).unwrap();
        assert!(rerun.is_empty());
        assert_eq!(
            fs::read_to_string(src_root.join("components/ui/mod.rs")).unwrap(),
            "pub mod button_group;\n"
        );
    }

    #[test]
    fn wires_main_rs_after_inner_docs_and_multiline_inner_attributes_idempotently() {
        let dir = TempDir::new().unwrap();
        let src_root = dir.path().join("src");
        fs::create_dir_all(src_root.join("components/ui")).unwrap();

        let main_rs = src_root.join("main.rs");
        let initial = r#"//! App crate doc comment
/* Leading header block comment */
#![allow(
    dead_code,
    unused_imports,
)]

use dioxus::prelude::*;

fn main() {
    println!("keep me untouched");
}
"#;
        fs::write(&main_rs, initial).unwrap();

        let button_rs = src_root.join("components/ui/button.rs");
        fs::write(&button_rs, "pub fn Button() {}\n").unwrap();

        // Dry run does not mutate main.rs
        let dry = ensure_mod_declarations(dir.path(), &src_root, &button_rs, true).unwrap();
        assert_eq!(dry.len(), 3);
        assert_eq!(fs::read_to_string(&main_rs).unwrap(), initial);

        // Real run wires `mod components;` after `#![allow(...)]`
        let updates = ensure_mod_declarations(dir.path(), &src_root, &button_rs, false).unwrap();
        assert_eq!(updates.len(), 3);
        assert_eq!(updates.last().unwrap().mod_file, main_rs);
        assert_eq!(updates.last().unwrap().module_name, "components");

        let updated = fs::read_to_string(&main_rs).unwrap();
        syn::parse_file(&updated).expect("updated main.rs must be valid Rust");
        let attr_pos = updated.find(")]").unwrap();
        let mod_pos = updated.find("mod components;").unwrap();
        let use_pos = updated.find("use dioxus::prelude::*;").unwrap();
        assert!(attr_pos < mod_pos, "mod must come after #![allow(...)]:\n{updated}");
        assert!(mod_pos < use_pos, "mod must come before user code:\n{updated}");
        assert!(updated.contains("println!(\"keep me untouched\");"));

        // Second run is strictly idempotent
        let rerun = ensure_mod_declarations(dir.path(), &src_root, &button_rs, false).unwrap();
        assert!(rerun.is_empty());
        assert_eq!(fs::read_to_string(&main_rs).unwrap(), updated);

        // Already-declared variants (pub(crate) mod / inline mod) are also skipped
        fs::write(
            &main_rs,
            "pub(crate) mod hooks;\nmod lib {\n    pub fn helper() {}\n}\nfn main() {}\n",
        )
        .unwrap();
        assert!(ensure_crate_root_mod(&src_root, "hooks", false).unwrap().is_none());
        assert!(ensure_crate_root_mod(&src_root, "lib", false).unwrap().is_none());
    }

    #[test]
    fn wires_lib_rs_for_direct_utils_rs_and_guards_e0761_collision() {
        let dir = TempDir::new().unwrap();
        let src_root = dir.path().join("src");
        fs::create_dir_all(&src_root).unwrap();

        let lib_rs = src_root.join("lib.rs");
        fs::write(&lib_rs, "//! Library crate\n\npub fn version() -> &'static str { \"1\" }\n")
            .unwrap();

        // Direct child `src/utils.rs` wires `pub mod utils;` into `src/lib.rs`
        let utils_rs = src_root.join("utils.rs");
        fs::write(&utils_rs, "pub fn cn() {}\n").unwrap();
        assert_eq!(
            top_level_mod_name(&src_root, &utils_rs).as_deref(),
            Some("utils")
        );

        let updates = ensure_mod_declarations(dir.path(), &src_root, &utils_rs, false).unwrap();
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].mod_file, lib_rs);
        assert_eq!(updates[0].module_name, "utils");

        let lib_content = fs::read_to_string(&lib_rs).unwrap();
        syn::parse_file(&lib_content).expect("updated lib.rs must be valid Rust");
        assert!(lib_content.contains("pub mod utils;"), "got:\n{lib_content}");
        assert!(lib_content.contains("pub fn version()"));

        // `src/lib/utils.rs` inside a `src/lib.rs` crate triggers explicit E0761 guard
        let colliding = src_root.join("lib/utils.rs");
        fs::create_dir_all(colliding.parent().unwrap()).unwrap();
        fs::write(&colliding, "pub fn cn() {}\n").unwrap();

        let err = ensure_mod_declarations(dir.path(), &src_root, &colliding, false).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("E0761"), "expected E0761 in error: {msg}");
        assert!(
            msg.contains("aliases.utils = \"crate::utils\""),
            "expected actionable hint in error: {msg}"
        );
        assert!(
            !src_root.join("lib/mod.rs").exists(),
            "must fail fast before creating src/lib/mod.rs"
        );
    }

    #[test]
    fn emits_pascal_namespace_alias_for_compound_ui_components_only() {
        let dir = TempDir::new().unwrap();
        let src_root = dir.path().join("src");
        let ui_dir = src_root.join("components/ui");
        fs::create_dir_all(&ui_dir).unwrap();

        let compound_src = r#"
#[component]
pub fn Accordion() -> Element { todo!() }
#[component]
pub fn AccordionItem() -> Element { todo!() }
"#;
        let accordion_rs = ui_dir.join("accordion.rs");
        fs::write(&accordion_rs, compound_src).unwrap();

        // (a) Compound `accordion` emits both `pub mod accordion;` and PascalCase alias; parent stays `pub mod ui;`
        let updates = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &accordion_rs,
            false,
        )
        .unwrap();
        assert_eq!(updates.len(), 2);
        assert_eq!(
            fs::read_to_string(ui_dir.join("mod.rs")).unwrap(),
            "pub mod accordion;\n#[allow(non_snake_case)] pub use accordion as Accordion;\n"
        );
        assert_eq!(
            fs::read_to_string(src_root.join("components/mod.rs")).unwrap(),
            "pub mod ui;\n"
        );

        // Idempotent rerun
        let rerun = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &accordion_rs,
            false,
        )
        .unwrap();
        assert!(rerun.is_empty());

        // (b) `input_otp` maps to `InputOTP`
        let input_otp_rs = ui_dir.join("input_otp.rs");
        fs::write(
            &input_otp_rs,
            "#[component]\npub fn InputOTP() -> Element { todo!() }\n#[component]\npub fn InputOTPGroup() -> Element { todo!() }\n",
        )
        .unwrap();
        let otp_updates = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &input_otp_rs,
            false,
        )
        .unwrap();
        assert_eq!(otp_updates.len(), 1);
        let ui_mod = fs::read_to_string(ui_dir.join("mod.rs")).unwrap();
        assert!(
            ui_mod.contains("#[allow(non_snake_case)] pub use input_otp as InputOTP;\n"),
            "got:\n{ui_mod}"
        );

        // (c) Pre-existing `pub mod accordion;` upgrade emits missing alias idempotently (and respects dry_run)
        fs::write(ui_dir.join("mod.rs"), "pub mod accordion;\n").unwrap();
        let dry_upgrade = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &accordion_rs,
            true,
        )
        .unwrap();
        assert_eq!(dry_upgrade.len(), 1);
        assert!(!dry_upgrade[0].written);
        assert_eq!(
            fs::read_to_string(ui_dir.join("mod.rs")).unwrap(),
            "pub mod accordion;\n"
        );

        let upgrade = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &accordion_rs,
            false,
        )
        .unwrap();
        assert_eq!(upgrade.len(), 1);
        assert!(upgrade[0].written);
        assert_eq!(
            fs::read_to_string(ui_dir.join("mod.rs")).unwrap(),
            "pub mod accordion;\n#[allow(non_snake_case)] pub use accordion as Accordion;\n"
        );

        // (d) Atomic `button` emits only `pub mod button;`
        let button_rs = ui_dir.join("button.rs");
        fs::write(&button_rs, "#[component]\npub fn Button() -> Element { todo!() }\n").unwrap();
        let _ = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &button_rs,
            false,
        )
        .unwrap();
        let ui_mod_after_btn = fs::read_to_string(ui_dir.join("mod.rs")).unwrap();
        assert!(ui_mod_after_btn.contains("pub mod button;\n"));
        assert!(!ui_mod_after_btn.contains("pub use button as Button;"));

        // (e) Non-`ui` directories (`blocks/`, `hooks/`) emit no PascalCase alias even for multi-component files
        let blocks_dir = src_root.join("components/blocks");
        fs::create_dir_all(&blocks_dir).unwrap();
        let block_rs = blocks_dir.join("dashboard_01.rs");
        fs::write(&block_rs, compound_src).unwrap();
        let _ = ensure_mod_declarations_with_ui_dir(
            dir.path(),
            &src_root,
            Some(&ui_dir),
            &block_rs,
            false,
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(blocks_dir.join("mod.rs")).unwrap(),
            "pub mod dashboard_01;\n"
        );
    }
}
