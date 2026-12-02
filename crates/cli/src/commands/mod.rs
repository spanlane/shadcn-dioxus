pub mod add;
pub mod apply;
pub mod build;
pub mod diff;
pub mod docs;
pub mod info;
pub mod init;
pub mod mcp;
pub mod migrate;
pub mod preset;
pub mod registry;
pub mod search;
pub mod update;
pub mod view;

use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::cli::{Cli, Command};

/// Dispatches a parsed `Cli` invocation to the corresponding command handler.
pub fn dispatch(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Init(args) => init::run(args),
        Command::Add(args) => add::run(args),
        Command::Diff(args) => diff::run(args),
        Command::Build(args) => build::run(args),
        Command::Registry(args) => registry::run(args),
        Command::Info(args) => info::run(args),
        Command::View(args) => view::run(args),
        Command::Search(args) => search::run(args),
        Command::Apply(args) => apply::run(args),
        Command::Preset(args) => preset::run(args),
        Command::Docs(args) => docs::run(args),
        Command::Update(args) => update::run(args),
        Command::Mcp(args) => mcp::run(args),
        Command::Migrate(args) => migrate::run(args),
    }
}

/// Resolves an optional `--cwd` argument to an absolute path.
pub(crate) fn resolve_cwd(cwd: Option<&PathBuf>) -> Result<PathBuf> {
    let current = std::env::current_dir().context("failed to determine current working directory")?;
    match cwd {
        Some(path) if path.is_absolute() => Ok(path.clone()),
        Some(path) => Ok(current.join(path)),
        None => Ok(current),
    }
}
