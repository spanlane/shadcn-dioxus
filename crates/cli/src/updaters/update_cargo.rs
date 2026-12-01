use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use toml_edit::{DocumentMut, Item, Table, value};

/// Summary of dependency mutations planned or applied to `Cargo.toml`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CargoUpdateReport {
    pub added_deps: Vec<(String, String)>,
    pub added_dev_deps: Vec<(String, String)>,
    pub skipped_existing: Vec<String>,
    pub skipped_due_to_flag: Vec<String>,
    pub written: bool,
}

/// Parses a `"pkg@ver"` specification (splitting on the last `@` where lhs is non-empty).
pub fn parse_dep_spec(spec: &str) -> (String, String) {
    let trimmed = spec.trim();
    if let Some(idx) = trimmed.rfind('@') {
        let lhs = trimmed[..idx].trim();
        let rhs = trimmed[idx + 1..].trim();
        if !lhs.is_empty() && !rhs.is_empty() {
            return (lhs.to_string(), rhs.to_string());
        }
    }
    (trimmed.to_string(), "*".to_string())
}

/// Losslessly updates `[dependencies]` and `[dev-dependencies]` in `Cargo.toml` using `toml_edit`.
///
/// - Preserves comments, key ordering, and formatting.
/// - Never overwrites already-present dependency entries.
/// - Skips all writes when `no_deps_install || dry_run`.
pub fn update_cargo_dependencies(
    cargo_toml_path: &Path,
    deps: &[String],
    dev_deps: &[String],
    no_deps_install: bool,
    dry_run: bool,
) -> Result<CargoUpdateReport> {
    let mut report = CargoUpdateReport::default();

    if no_deps_install {
        let mut seen = HashSet::new();
        for spec in deps.iter().chain(dev_deps.iter()) {
            let (name, _) = parse_dep_spec(spec);
            if !name.is_empty() && seen.insert(name.clone()) {
                report.skipped_due_to_flag.push(name);
            }
        }
        return Ok(report);
    }

    if deps.is_empty() && dev_deps.is_empty() {
        return Ok(report);
    }

    let raw = fs::read_to_string(cargo_toml_path)
        .with_context(|| format!("failed to read {}", cargo_toml_path.display()))?;
    let mut doc: DocumentMut = raw
        .parse()
        .with_context(|| format!("failed to parse {}", cargo_toml_path.display()))?;

    apply_dep_section(&mut doc, "dependencies", deps, &mut report.added_deps, &mut report.skipped_existing);
    apply_dep_section(
        &mut doc,
        "dev-dependencies",
        dev_deps,
        &mut report.added_dev_deps,
        &mut report.skipped_existing,
    );

    let has_changes = !report.added_deps.is_empty() || !report.added_dev_deps.is_empty();
    if has_changes && !dry_run {
        fs::write(cargo_toml_path, doc.to_string())
            .with_context(|| format!("failed to write {}", cargo_toml_path.display()))?;
        report.written = true;
    }

    Ok(report)
}

fn apply_dep_section(
    doc: &mut DocumentMut,
    section: &str,
    specs: &[String],
    added: &mut Vec<(String, String)>,
    skipped_existing: &mut Vec<String>,
) {
    if specs.is_empty() {
        return;
    }

    let mut seen = HashSet::new();
    let mut pending = Vec::new();
    for spec in specs {
        let (name, ver) = parse_dep_spec(spec);
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        let exists = doc
            .get(section)
            .and_then(Item::as_table_like)
            .is_some_and(|tbl| tbl.contains_key(&name));
        if exists {
            skipped_existing.push(name);
        } else {
            pending.push((name, ver));
        }
    }

    if pending.is_empty() {
        return;
    }

    if !doc.contains_key(section) {
        doc.insert(section, Item::Table(Table::new()));
    }
    if let Some(table) = doc.get_mut(section).and_then(Item::as_table_like_mut) {
        for (name, ver) in pending {
            table.insert(&name, value(ver.clone()));
            added.push((name, ver));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn preserves_comments_skips_existing_and_honors_flags() {
        let dir = TempDir::new().unwrap();
        let cargo_path = dir.path().join("Cargo.toml");
        let initial = r#"[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[dependencies]
# Keep this comment intact
dioxus = "0.8.0-alpha.4"
monoxus = { version = "0.2.3", features = ["native"] }
"#;
        fs::write(&cargo_path, initial).unwrap();

        // no_deps_install does not touch disk
        let skipped_report = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string(), "monoxus@0.2.3".to_string()],
            &[],
            true,
            false,
        )
        .unwrap();
        assert!(!skipped_report.written);
        assert_eq!(skipped_report.skipped_due_to_flag, vec!["tw_merge", "monoxus"]);
        assert_eq!(fs::read_to_string(&cargo_path).unwrap(), initial);

        // dry_run reports planned additions without writing
        let dry_report = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string(), "monoxus@0.2.3".to_string()],
            &["tempfile@3".to_string()],
            false,
            true,
        )
        .unwrap();
        assert!(!dry_report.written);
        assert_eq!(dry_report.added_deps, vec![("tw_merge".to_string(), "0.1".to_string())]);
        assert_eq!(dry_report.added_dev_deps, vec![("tempfile".to_string(), "3".to_string())]);
        assert_eq!(dry_report.skipped_existing, vec!["monoxus"]);
        assert_eq!(fs::read_to_string(&cargo_path).unwrap(), initial);

        // Real write preserves comments and existing table entry
        let real_report = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string(), "monoxus@0.2.3".to_string()],
            &["tempfile@3".to_string()],
            false,
            false,
        )
        .unwrap();
        assert!(real_report.written);

        let updated = fs::read_to_string(&cargo_path).unwrap();
        assert!(updated.contains("# Keep this comment intact"));
        assert!(updated.contains(r#"monoxus = { version = "0.2.3", features = ["native"] }"#));
        assert!(updated.contains(r#"tw_merge = "0.1""#));
        assert!(updated.contains(r#"tempfile = "3""#));

        // Second run is idempotent
        let rerun = update_cargo_dependencies(
            &cargo_path,
            &["tw_merge@0.1".to_string()],
            &["tempfile@3".to_string()],
            false,
            false,
        )
        .unwrap();
        assert!(!rerun.written);
        assert!(rerun.added_deps.is_empty());
        assert_eq!(rerun.skipped_existing, vec!["tw_merge", "tempfile"]);
    }
}
