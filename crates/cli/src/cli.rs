use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Top-level CLI parser for `shadcn-dioxus`.
#[derive(Debug, Parser)]
#[command(
    name = "shadcn-dioxus",
    version,
    about = "CLI for installing and managing shadcn-dioxus components."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// Supported MVP CLI subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Initialize a project with `components.json`, base CSS, and utility helpers.
    #[command(visible_alias = "create")]
    Init(InitArgs),

    /// Add one or more components from a registry into the project.
    Add(AddArgs),

    /// Check for updates against the registry and display unified diffs.
    Diff(DiffArgs),

    /// Build a static registry distribution (`<output>/<name>.json` + `index.json`).
    Build(BuildArgs),

    /// Registry authoring and build utilities.
    Registry(RegistryArgs),

    /// Inspect project configuration, versions, paths, and installed UI modules.
    Info(InfoArgs),

    /// Fetch and print raw registry item JSON payloads.
    View(ViewArgs),

    /// Search and filter items in one or more registries.
    #[command(visible_alias = "list")]
    Search(SearchArgs),
}

/// Arguments for `shadcn-dioxus init` (alias `create`).
#[derive(Debug, Clone, Args)]
pub struct InitArgs {
    /// Optional components to install immediately after initialization.
    pub components: Vec<String>,

    /// Bit-packed shadcn preset code (e.g. `b0`, `a0`).
    #[arg(short = 'p', long)]
    pub preset: Option<String>,

    /// Skip confirmation prompts.
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Use default configuration values.
    #[arg(short = 'd', long)]
    pub defaults: bool,

    /// Overwrite existing `components.json` (backing up to `components.json.bak`) and CSS file.
    #[arg(short = 'f', long)]
    pub force: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Suppress non-error output.
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Visual style name (e.g. `nova`, `vega`, `maia`, `lyra`, `mira`, `luma`, `sera`, `rhea`).
    #[arg(long, default_value = "nova")]
    pub style: String,

    /// Base color palette name (e.g. `neutral`, `stone`, `zinc`, `gray`).
    #[arg(long, default_value = "neutral")]
    pub base_color: String,

    /// Path to Tailwind v4 CSS entry file relative to project root.
    #[arg(long, default_value = "assets/input.css")]
    pub css: String,

    /// Enable CSS custom properties for theming (default: true).
    #[arg(long, conflicts_with = "no_css_variables")]
    pub css_variables: bool,

    /// Disable CSS custom properties for theming.
    #[arg(long, conflicts_with = "css_variables")]
    pub no_css_variables: bool,

    /// Enable right-to-left (RTL) support.
    #[arg(long)]
    pub rtl: bool,

    /// Do not edit `Cargo.toml` dependencies.
    #[arg(long)]
    pub no_deps_install: bool,

    /// Skip preflight environment checks.
    #[arg(long)]
    pub skip_preflight: bool,

    /// HTTP/HTTPS proxy URL for registry requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,

    /// Registry URL or local directory override.
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,

    /// Module alias for components (default: `crate::components`).
    #[arg(long)]
    pub components_alias: Option<String>,

    /// Module alias for utils (default: `crate::lib::utils`).
    #[arg(long)]
    pub utils_alias: Option<String>,

    /// Module alias for UI primitives (default: `crate::components::ui`).
    #[arg(long)]
    pub ui_alias: Option<String>,

    /// Module alias for hooks (default: `crate::hooks`).
    #[arg(long)]
    pub hooks_alias: Option<String>,

    /// Module alias for lib helpers (default: `crate::lib`).
    #[arg(long)]
    pub lib_alias: Option<String>,
}

/// Arguments for `shadcn-dioxus add`.
#[derive(Debug, Clone, Args)]
pub struct AddArgs {
    /// Component names, namespace specifiers, URLs, or local JSON paths to install.
    pub components: Vec<String>,

    /// Skip confirmation prompts.
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Overwrite existing files that differ from registry output.
    #[arg(short = 'o', long)]
    pub overwrite: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Add all items from the configured registry catalog.
    #[arg(short = 'a', long)]
    pub all: bool,

    /// Optional destination directory override for added files.
    #[arg(short = 'p', long)]
    pub path: Option<PathBuf>,

    /// Suppress non-error output.
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Preview planned changes without writing to disk.
    #[arg(long)]
    pub dry_run: bool,

    /// Show unified diff for planned files (optionally filtered by path substring); implies `--dry-run`.
    #[arg(long, num_args = 0..=1, default_missing_value = "", value_name = "PATH")]
    pub diff: Option<String>,

    /// View transformed file contents before writing (optionally filtered by path substring); implies `--dry-run`.
    #[arg(long, num_args = 0..=1, default_missing_value = "", value_name = "PATH")]
    pub view: Option<String>,

    /// Do not edit `Cargo.toml` dependencies.
    #[arg(long)]
    pub no_deps_install: bool,

    /// Skip preflight environment checks.
    #[arg(long)]
    pub skip_preflight: bool,

    /// HTTP/HTTPS proxy URL for registry requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,

    /// Registry URL or local directory override.
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,
}

/// Arguments for `shadcn-dioxus diff`.
#[derive(Debug, Clone, Args)]
pub struct DiffArgs {
    /// Component name to diff against the registry (omit to scan all installed components).
    pub component: Option<String>,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Registry URL or local directory override.
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,

    /// HTTP/HTTPS proxy URL for registry requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,
}

/// Arguments for `shadcn-dioxus build` and `shadcn-dioxus registry build`.
#[derive(Debug, Clone, Args)]
pub struct BuildArgs {
    /// Path to source `registry.json` manifest.
    #[arg(default_value = "registry.json")]
    pub registry: PathBuf,

    /// Output directory for built `<name>.json` files and `index.json`.
    #[arg(short = 'o', long, default_value = "public/r")]
    pub output: PathBuf,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,
}

/// Arguments for `shadcn-dioxus registry`.
#[derive(Debug, Clone, Args)]
pub struct RegistryArgs {
    #[command(subcommand)]
    pub command: RegistryCommand,
}

/// Subcommands under `shadcn-dioxus registry`.
#[derive(Debug, Clone, Subcommand)]
pub enum RegistryCommand {
    /// Build a static registry distribution from `registry.json`.
    Build(BuildArgs),
}

/// Arguments for `shadcn-dioxus info`.
#[derive(Debug, Clone, Args)]
pub struct InfoArgs {
    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Emit machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `shadcn-dioxus view`.
#[derive(Debug, Clone, Args)]
pub struct ViewArgs {
    /// One or more registry item specifiers to fetch and print.
    #[arg(required = true)]
    pub items: Vec<String>,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Registry URL or local directory override.
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,

    /// HTTP/HTTPS proxy URL for registry requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,
}

/// Arguments for `shadcn-dioxus search` (alias `list`).
#[derive(Debug, Clone, Args)]
pub struct SearchArgs {
    /// Optional registry namespaces, URLs, or local directories to search.
    pub registries: Vec<String>,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Case-insensitive substring query matching name, title, or description.
    #[arg(short = 'q', long)]
    pub query: Option<String>,

    /// Filter by registry item type (e.g. `registry:ui` or `ui`).
    #[arg(short = 't', long = "type")]
    pub item_type: Option<String>,

    /// Maximum number of results to return.
    #[arg(short = 'l', long, default_value_t = 100)]
    pub limit: usize,

    /// Number of matching results to skip.
    #[arg(short = 'o', long, default_value_t = 0)]
    pub offset: usize,

    /// Emit machine-readable `SearchResults` JSON output.
    #[arg(long)]
    pub json: bool,

    /// Registry URL or local directory override.
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,

    /// HTTP/HTTPS proxy URL for registry requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,
}
