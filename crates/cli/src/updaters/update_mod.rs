use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::kebab_to_snake_case;

/// Record of a single `mod.rs` parent-chain update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModUpdate {
    pub mod_file: PathBuf,
    pub module_name: String,
    pub created: bool,
    pub written: bool,
}

/// Walks parent directories from `written_rs_path` up to `src_root`, creating or idempotently
/// appending `pub mod <snake_case>;` in each `mod.rs` without duplicates (`DEC-A3-03`).
///
/// Stops before `src_root` so `src/mod.rs` is never created and `lib.rs`/`main.rs` are untouched.
pub fn ensure_mod_declarations(
    _project_root: &Path,
    src_root: &Path,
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

    let mut updates = Vec::new();
    let mut child_mod = kebab_to_snake_case(stem);
    let mut current_dir = written_rs_path.parent();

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

        if !has_mod_declaration(&existing, &child_mod) {
            let created = !mod_file.exists();
            let mut next_content = existing;
            if !next_content.is_empty() && !next_content.ends_with('\n') {
                next_content.push('\n');
            }
            next_content.push_str(&format!("pub mod {child_mod};\n"));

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

    Ok(updates)
}

fn has_mod_declaration(content: &str, module_name: &str) -> bool {
    let target_pub = format!("pub mod {module_name};");
    let target_priv = format!("mod {module_name};");
    let target_suffix = format!(" mod {module_name};");

    content.lines().any(|line| {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            return false;
        }
        let code = trimmed.split("//").next().unwrap_or(trimmed).trim();
        code == target_pub || code == target_priv || code.ends_with(&target_suffix)
    })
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
}
