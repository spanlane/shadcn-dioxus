use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// Result of planning or applying an `.env` / `.env.local` file update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvUpdateReport {
    pub env_path: PathBuf,
    pub added: Vec<(String, String)>,
    pub skipped_existing: Vec<String>,
    pub created: bool,
    pub written: bool,
}

/// Resolves the target env file for a project: `.env.local` if it exists,
/// else `.env` if it exists, else `.env.local`.
pub fn resolve_env_file_path(project_root: &Path) -> PathBuf {
    let env_local = project_root.join(".env.local");
    if env_local.exists() {
        return env_local;
    }
    let env_file = project_root.join(".env");
    if env_file.exists() {
        return env_file;
    }
    env_local
}

/// Pure transformation appending missing `env_vars` (in deterministic `BTreeMap` order)
/// while preserving comments, blank lines, `export KEY=...`, and existing keys (even empty).
pub fn transform_env_content(
    existing: &str,
    env_vars: &BTreeMap<String, String>,
) -> (String, Vec<(String, String)>, Vec<String>) {
    let existing_keys = parse_existing_env_keys(existing);
    let mut added = Vec::new();
    let mut skipped_existing = Vec::new();

    for (key, value) in env_vars {
        if existing_keys.contains(key) {
            skipped_existing.push(key.clone());
        } else {
            added.push((key.clone(), value.clone()));
        }
    }

    if added.is_empty() {
        return (existing.to_string(), added, skipped_existing);
    }

    let mut out = existing.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }

    for (key, value) in &added {
        out.push_str(&format!("{key}={}\n", format_env_value(value)));
    }

    (out, added, skipped_existing)
}

/// Appends missing environment variables to `env_path`, preserving existing keys and formatting.
///
/// Does not create or modify `env_path` when `added` is empty or `dry_run` is `true`.
pub fn update_env_vars(
    env_path: &Path,
    env_vars: &BTreeMap<String, String>,
    dry_run: bool,
) -> Result<EnvUpdateReport> {
    let existed = env_path.exists();
    let existing = if existed {
        fs::read_to_string(env_path)
            .with_context(|| format!("failed to read env file {}", env_path.display()))?
    } else {
        String::new()
    };

    let (updated_content, added, skipped_existing) = transform_env_content(&existing, env_vars);
    let mut written = false;
    let mut created = false;

    if !added.is_empty() && !dry_run {
        if let Some(parent) = env_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create directory {}", parent.display())
                })?;
            }
        }
        fs::write(env_path, &updated_content)
            .with_context(|| format!("failed to write env file {}", env_path.display()))?;
        written = true;
        created = !existed;
    }

    Ok(EnvUpdateReport {
        env_path: env_path.to_path_buf(),
        added,
        skipped_existing,
        created,
        written,
    })
}

fn parse_existing_env_keys(content: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let stripped = trimmed
            .strip_prefix("export")
            .and_then(|rest| rest.strip_prefix(|c: char| c.is_ascii_whitespace()))
            .map(str::trim_start)
            .unwrap_or(trimmed);
        if let Some((key, _)) = stripped.split_once('=') {
            let key = key.trim();
            if !key.is_empty() {
                keys.insert(key.to_string());
            }
        }
    }
    keys
}

fn format_env_value(value: &str) -> String {
    let needs_quoting = value
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '#' | '"' | '\'' | '\\' | '\n' | '\r'));
    if !needs_quoting {
        return value.to_string();
    }

    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn resolves_env_file_path_with_local_precedence() {
        let dir = TempDir::new().unwrap();
        assert_eq!(resolve_env_file_path(dir.path()), dir.path().join(".env.local"));

        fs::write(dir.path().join(".env"), "A=1\n").unwrap();
        assert_eq!(resolve_env_file_path(dir.path()), dir.path().join(".env"));

        fs::write(dir.path().join(".env.local"), "B=2\n").unwrap();
        assert_eq!(resolve_env_file_path(dir.path()), dir.path().join(".env.local"));
    }

    #[test]
    fn preserves_comments_exports_empty_keys_and_quotes_special_values() {
        let existing = "# App config\n\nexport API_KEY=existing-secret\nEMPTY_KEY=\n";
        let vars = BTreeMap::from([
            ("API_KEY".to_string(), "should-not-overwrite".to_string()),
            ("EMPTY_KEY".to_string(), "also-skip".to_string()),
            ("APP_URL".to_string(), "https://example.com".to_string()),
            ("GREETING".to_string(), "hello world".to_string()),
            ("WITH_HASH".to_string(), "val#1".to_string()),
            ("MULTILINE".to_string(), "line1\nline2\"q".to_string()),
        ]);

        let (updated, added, skipped) = transform_env_content(existing, &vars);
        assert_eq!(skipped, vec!["API_KEY".to_string(), "EMPTY_KEY".to_string()]);
        assert_eq!(added.len(), 4);
        assert!(updated.starts_with(existing));
        assert!(updated.contains("APP_URL=https://example.com\n"));
        assert!(updated.contains("GREETING=\"hello world\"\n"));
        assert!(updated.contains("WITH_HASH=\"val#1\"\n"));
        assert!(updated.contains("MULTILINE=\"line1\\nline2\\\"q\"\n"));
        assert!(!updated.contains("should-not-overwrite"));
        assert!(!updated.contains("also-skip"));
    }

    #[test]
    fn update_env_vars_respects_dry_run_and_no_op_without_creating_file() {
        let dir = TempDir::new().unwrap();
        let env_path = dir.path().join(".env.local");

        // Empty map does not create file
        let empty_report = update_env_vars(&env_path, &BTreeMap::new(), false).unwrap();
        assert!(empty_report.added.is_empty());
        assert!(!empty_report.created);
        assert!(!empty_report.written);
        assert!(!env_path.exists());

        let vars = BTreeMap::from([("TOKEN".to_string(), "abc123".to_string())]);

        // Dry run does not create file
        let dry_report = update_env_vars(&env_path, &vars, true).unwrap();
        assert_eq!(dry_report.added, vec![("TOKEN".to_string(), "abc123".to_string())]);
        assert!(!dry_report.created);
        assert!(!dry_report.written);
        assert!(!env_path.exists());

        // Real write creates file
        let write_report = update_env_vars(&env_path, &vars, false).unwrap();
        assert!(write_report.created);
        assert!(write_report.written);
        assert_eq!(fs::read_to_string(&env_path).unwrap(), "TOKEN=abc123\n");

        // Second run is a no-op
        let second_report = update_env_vars(&env_path, &vars, false).unwrap();
        assert!(second_report.added.is_empty());
        assert_eq!(second_report.skipped_existing, vec!["TOKEN".to_string()]);
        assert!(!second_report.created);
        assert!(!second_report.written);
    }
}
