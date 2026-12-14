use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use shadcn_dioxus_schema::{ComponentsJson, RegistryItemFile};
use similar::TextDiff;

use crate::config::resolve_item_file_target;
use crate::transformers::{TransformContext, transform_rust_source};

/// Action planned for a single destination file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAction {
    Create,
    Update,
    SkipIdentical,
    SkipExists,
}

/// Planned file update including old/new contents for dry-run, diff, or apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFileUpdate {
    pub target_path: PathBuf,
    pub relative_display: String,
    pub action: FileAction,
    pub old_content: Option<String>,
    pub new_content: String,
}

/// Summary of applied file updates.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FileApplyReport {
    pub created: Vec<PathBuf>,
    pub updated: Vec<PathBuf>,
    pub skipped_identical: Vec<PathBuf>,
    pub skipped_existing: Vec<PathBuf>,
}

/// Plans all file writes for `files`, validating paths via `is_safe_target` and running
/// `transform_rust_source` on `.rs` files.
pub fn plan_file_updates(
    project_root: &Path,
    config: &ComponentsJson,
    files: &[RegistryItemFile],
    transform_ctx: &TransformContext,
    overwrite: bool,
) -> Result<Vec<PlannedFileUpdate>> {
    let mut plans = Vec::with_capacity(files.len());

    for file in files {
        let target_path = resolve_item_file_target(project_root, config, file)?;
        let raw_content = file.content.as_deref().unwrap_or_default();
        let new_content = if target_path.extension().and_then(|e| e.to_str()) == Some("rs") {
            transform_rust_source(raw_content, transform_ctx)
                .with_context(|| format!("failed to transform Rust source for `{}`", file.path))?
        } else {
            raw_content.to_string()
        };

        let relative_display = target_path
            .strip_prefix(project_root)
            .unwrap_or(&target_path)
            .to_string_lossy()
            .replace('\\', "/");

        let (action, old_content) = if target_path.exists() {
            let existing = fs::read_to_string(&target_path)
                .with_context(|| format!("failed to read existing file {}", target_path.display()))?;
            if existing == new_content {
                (FileAction::SkipIdentical, Some(existing))
            } else if overwrite {
                (FileAction::Update, Some(existing))
            } else {
                (FileAction::SkipExists, Some(existing))
            }
        } else {
            (FileAction::Create, None)
        };

        plans.push(PlannedFileUpdate {
            target_path,
            relative_display,
            action,
            old_content,
            new_content,
        });
    }

    Ok(plans)
}

/// Applies planned file updates to disk (or returns the report without writing on `dry_run`).
pub fn apply_file_updates(
    plans: &[PlannedFileUpdate],
    dry_run: bool,
) -> Result<FileApplyReport> {
    let mut report = FileApplyReport::default();

    for plan in plans {
        match plan.action {
            FileAction::Create => {
                if !dry_run {
                    if let Some(parent) = plan.target_path.parent() {
                        fs::create_dir_all(parent).with_context(|| {
                            format!("failed to create directory {}", parent.display())
                        })?;
                    }
                    fs::write(&plan.target_path, &plan.new_content).with_context(|| {
                        format!("failed to write {}", plan.target_path.display())
                    })?;
                }
                report.created.push(plan.target_path.clone());
            }
            FileAction::Update => {
                if !dry_run {
                    if let Some(parent) = plan.target_path.parent() {
                        fs::create_dir_all(parent).with_context(|| {
                            format!("failed to create directory {}", parent.display())
                        })?;
                    }
                    fs::write(&plan.target_path, &plan.new_content).with_context(|| {
                        format!("failed to write {}", plan.target_path.display())
                    })?;
                }
                report.updated.push(plan.target_path.clone());
            }
            FileAction::SkipIdentical => {
                report.skipped_identical.push(plan.target_path.clone());
            }
            FileAction::SkipExists => {
                report.skipped_existing.push(plan.target_path.clone());
            }
        }
    }

    Ok(report)
}

/// Formats a standard unified diff using `similar::TextDiff`.
pub fn format_unified_diff(path_label: &str, old: &str, new: &str) -> String {
    TextDiff::from_lines(old, new)
        .unified_diff()
        .header(&format!("a/{path_label}"), &format!("b/{path_label}"))
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shadcn_dioxus_schema::RegistryItemType;
    use tempfile::TempDir;

    #[test]
    fn plans_applies_respects_overwrite_and_formats_unified_diff() {
        let dir = TempDir::new().unwrap();
        let cfg = ComponentsJson::default();
        let ctx = TransformContext::new(cfg.clone(), "");

        let file = RegistryItemFile {
            path: "ui/button.rs".to_string(),
            content: Some("pub fn button_class() -> &'static str {\n    \"flex cn-logical-sides\"\n}\n".to_string()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        };

        // Plan & dry-run does not write to disk
        let plans = plan_file_updates(dir.path(), &cfg, std::slice::from_ref(&file), &ctx, false).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].action, FileAction::Create);
        assert!(plans[0].new_content.contains("\"flex\""));
        assert!(!plans[0].new_content.contains("cn-logical-sides"));

        let dry_report = apply_file_updates(&plans, true).unwrap();
        assert_eq!(dry_report.created.len(), 1);
        assert!(!plans[0].target_path.exists());

        // Real write
        let write_report = apply_file_updates(&plans, false).unwrap();
        assert_eq!(write_report.created.len(), 1);
        assert!(plans[0].target_path.exists());

        // Identical re-plan skips
        let identical = plan_file_updates(dir.path(), &cfg, &[file], &ctx, false).unwrap();
        assert_eq!(identical[0].action, FileAction::SkipIdentical);

        // Modified file without overwrite -> SkipExists; with overwrite -> Update
        let modified = RegistryItemFile {
            path: "ui/button.rs".to_string(),
            content: Some("pub fn button() -> &'static str {\n    \"grid\"\n}\n".to_string()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        };
        let skip_plan = plan_file_updates(dir.path(), &cfg, std::slice::from_ref(&modified), &ctx, false).unwrap();
        assert_eq!(skip_plan[0].action, FileAction::SkipExists);

        let update_plan = plan_file_updates(dir.path(), &cfg, &[modified], &ctx, true).unwrap();
        assert_eq!(update_plan[0].action, FileAction::Update);

        let diff = format_unified_diff(
            &update_plan[0].relative_display,
            update_plan[0].old_content.as_deref().unwrap_or(""),
            &update_plan[0].new_content,
        );
        assert!(diff.contains("--- a/src/components/ui/button.rs"));
        assert!(diff.contains("+++ b/src/components/ui/button.rs"));
        assert!(diff.contains("-\"flex\"") || diff.contains("-    \"flex\""));
        assert!(diff.contains("+    \"grid\""));
    }
}
