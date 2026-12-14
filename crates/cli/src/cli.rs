use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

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

/// Supported CLI subcommands.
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

    /// Registry authoring, configuration, and validation utilities.
    Registry(RegistryArgs),

    /// Inspect project configuration, versions, paths, and installed UI modules.
    Info(InfoArgs),

    /// Fetch and print raw registry item JSON payloads.
    View(ViewArgs),

    /// Search and filter items in one or more registries.
    #[command(visible_alias = "list")]
    Search(SearchArgs),

    /// Apply a preset code, URL, or JSON theme/font payload to an existing project.
    Apply(ApplyArgs),

    /// Decode, resolve, encode, format URLs, or open shadcn preset codes.
    Preset(PresetArgs),

    /// Fetch and display component documentation markdown.
    Docs(DocsArgs),

    /// Check and update installed components against the registry.
    Update(UpdateArgs),

    /// Run the Model Context Protocol (MCP) stdio server or initialize MCP client configs.
    Mcp(McpArgs),

    /// Run project migrations (`icons`, `base-color`, `rtl`).
    Migrate(MigrateArgs),
}

/// Starter template for scaffolding a new Dioxus project (`web`, `fullstack`, or `native`).
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitTemplate {
    Web,
    Fullstack,
    Native,
}

/// Arguments for `shadcn-dioxus init` (alias `create`).
#[derive(Debug, Clone, Args)]
pub struct InitArgs {
    /// Optional components to install immediately after initialization.
    pub components: Vec<String>,

    /// Bit-packed shadcn preset code (e.g. `b0`, `a0`).
    #[arg(short = 'p', long)]
    pub preset: Option<String>,

    /// Scaffold a Dioxus starter template (`web`, `fullstack`, or `native`).
    #[arg(short = 't', long, value_enum)]
    pub template: Option<InitTemplate>,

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

    /// Register a namespaced registry in `components.json`.
    Add(RegistryAddArgs),

    /// Validate local, namespaced, or GitHub registry manifests and configurations.
    Validate(RegistryValidateArgs),
}

/// Arguments for `shadcn-dioxus registry add`.
#[derive(Debug, Clone, Args)]
pub struct RegistryAddArgs {
    /// Registry namespace starting with `@` (e.g. `@acme`).
    pub namespace: String,

    /// Registry URL template containing `{name}` (e.g. `https://acme.dev/r/{name}.json`).
    pub url: String,

    /// HTTP header in `Name: Value` format (repeatable).
    #[arg(long = "header", value_name = "NAME: VALUE")]
    pub headers: Vec<String>,

    /// Query parameter in `key=value` format (repeatable).
    #[arg(long = "param", value_name = "KEY=VALUE")]
    pub params: Vec<String>,

    /// Overwrite an existing namespace entry in `components.json`.
    #[arg(short = 'f', long)]
    pub force: bool,

    /// Suppress non-error output.
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,
}

/// Arguments for `shadcn-dioxus registry validate`.
#[derive(Debug, Clone, Args)]
pub struct RegistryValidateArgs {
    /// Optional target: local `.json` file or directory, `@namespace`, or `github:owner/repo[#ref]`.
    pub target: Option<String>,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// HTTP/HTTPS proxy URL for remote registry validation.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,

    /// Emit machine-readable JSON validation output.
    #[arg(long)]
    pub json: bool,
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

/// Arguments for `shadcn-dioxus apply`.
#[derive(Debug, Clone, Args)]
pub struct ApplyArgs {
    /// Optional positional preset code, URL, or local JSON file path.
    #[arg(value_name = "PRESET")]
    pub positional_preset: Option<String>,

    /// Preset code, URL, or local JSON file path.
    #[arg(short = 'p', long = "preset", value_name = "PRESET")]
    pub preset: Option<String>,

    /// Apply only a subset of the preset (`theme`, `font`, `fonts`, or comma-separated `theme,font`).
    #[arg(long)]
    pub only: Option<String>,

    /// Skip confirmation prompts.
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Preview planned changes without writing to disk.
    #[arg(long)]
    pub dry_run: bool,

    /// Suppress non-error output.
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// HTTP/HTTPS proxy URL for remote preset requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,
}

/// Arguments for `shadcn-dioxus preset`.
#[derive(Debug, Clone, Args)]
pub struct PresetArgs {
    #[command(subcommand)]
    pub command: PresetCommand,
}

/// Subcommands under `shadcn-dioxus preset`.
#[derive(Debug, Clone, Subcommand)]
pub enum PresetCommand {
    /// Decode a V1 (`a*`) or V2 (`b*`) Base62 preset code into its fields.
    Decode(PresetDecodeArgs),

    /// Resolve a preset code into light/dark/theme CSS variables and Google Fonts URL.
    Resolve(PresetResolveArgs),

    /// Encode explicit design-system options into a V2 (`b*`) Base62 preset code.
    Encode(PresetEncodeArgs),

    /// Format a studio, init, or markdown URL for a preset code.
    Url(PresetUrlArgs),

    /// Open (or print) the studio URL for a preset code.
    Open(PresetOpenArgs),
}

/// Arguments for `shadcn-dioxus preset decode`.
#[derive(Debug, Clone, Args)]
pub struct PresetDecodeArgs {
    /// Base62 preset code (V1 `a*` or V2 `b*`).
    pub code: String,

    /// Base site URL used when formatting the studio URL.
    #[arg(long, default_value = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN)]
    pub base_url: String,

    /// Emit machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `shadcn-dioxus preset resolve`.
#[derive(Debug, Clone, Args)]
pub struct PresetResolveArgs {
    /// Base62 preset code (V1 `a*` or V2 `b*`).
    pub code: String,

    /// Emit machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}

/// Arguments for `shadcn-dioxus preset encode`.
#[derive(Debug, Clone, Args)]
pub struct PresetEncodeArgs {
    /// Visual style name (e.g. `nova`, `vega`, `maia`).
    #[arg(long)]
    pub style: Option<String>,

    /// Base color palette (e.g. `neutral`, `stone`, `zinc`).
    #[arg(long)]
    pub base_color: Option<String>,

    /// Accent theme name (e.g. `neutral`, `blue`, `rose`).
    #[arg(long)]
    pub theme: Option<String>,

    /// Chart color palette (e.g. `neutral`, `blue`, `emerald`).
    #[arg(long)]
    pub chart_color: Option<String>,

    /// Icon library name (e.g. `lucide`, `tabler`, `phosphor`).
    #[arg(long)]
    pub icon_library: Option<String>,

    /// Body font key (e.g. `inter`, `geist`, `dm-sans`).
    #[arg(long)]
    pub font: Option<String>,

    /// Heading font key (e.g. `inherit`, `lora`, `playfair-display`).
    #[arg(long)]
    pub font_heading: Option<String>,

    /// Radius token (`default`, `none`, `small`, `medium`, `large`).
    #[arg(long)]
    pub radius: Option<String>,

    /// Menu accent mode (`subtle`, `bold`).
    #[arg(long)]
    pub menu_accent: Option<String>,

    /// Menu color mode (`default`, `inverted`, `default-translucent`, `inverted-translucent`).
    #[arg(long)]
    pub menu_color: Option<String>,

    /// Emit machine-readable JSON output.
    #[arg(long)]
    pub json: bool,
}

/// Output URL format for `shadcn-dioxus preset url`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum PresetUrlFormat {
    /// Studio preview URL (`{base}/create?preset={code}`).
    Studio,
    /// Init endpoint URL (`{base}/init?preset={code}`).
    Init,
    /// Markdown init instructions URL (`{base}/init.md?preset={code}`).
    Md,
}

/// Arguments for `shadcn-dioxus preset url`.
#[derive(Debug, Clone, Args)]
pub struct PresetUrlArgs {
    /// Base62 preset code (V1 `a*` or V2 `b*`).
    pub code: String,

    /// Base site URL.
    #[arg(long, default_value = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN)]
    pub base_url: String,

    /// URL format (`studio`, `init`, or `md`).
    #[arg(long, value_enum, default_value_t = PresetUrlFormat::Studio)]
    pub format: PresetUrlFormat,
}

/// Arguments for `shadcn-dioxus preset open`.
#[derive(Debug, Clone, Args)]
pub struct PresetOpenArgs {
    /// Base62 preset code (V1 `a*` or V2 `b*`).
    pub code: String,

    /// Base site URL.
    #[arg(long, default_value = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN)]
    pub base_url: String,

    /// Print the URL without launching the system browser.
    #[arg(long)]
    pub print_only: bool,
}

/// Arguments for `shadcn-dioxus docs`.
#[derive(Debug, Clone, Args)]
pub struct DocsArgs {
    /// Component name to fetch documentation for (e.g. `button`, `dialog`).
    pub component: String,

    /// Base site URL for remote markdown documentation.
    #[arg(long, default_value = shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN)]
    pub base_url: String,

    /// Optional local directory containing component markdown docs.
    #[arg(long)]
    pub source: Option<PathBuf>,

    /// Print raw markdown directly.
    #[arg(long)]
    pub raw: bool,

    /// Emit structured JSON output (`component`, `title`, `description`, `sections`, `source`, `markdown`).
    #[arg(long)]
    pub json: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// HTTP/HTTPS proxy URL for remote docs requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,
}

/// Arguments for `shadcn-dioxus update`.
#[derive(Debug, Clone, Args)]
pub struct UpdateArgs {
    /// Optional component names to update (omit or pass `--all` to scan installed components).
    pub items: Vec<String>,

    /// Check and update all installed components found in the registry catalog.
    #[arg(short = 'a', long)]
    pub all: bool,

    /// Preview outdated components and planned updates without writing to disk.
    #[arg(long)]
    pub dry_run: bool,

    /// Skip confirmation prompts.
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Suppress non-error output.
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,

    /// Registry URL or local directory override.
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,

    /// HTTP/HTTPS proxy URL for registry requests.
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,

    /// Do not edit `Cargo.toml` dependencies.
    #[arg(long)]
    pub no_deps_install: bool,
}

/// Arguments for `shadcn-dioxus mcp`.
#[derive(Args, Debug, Clone)]
pub struct McpArgs {
    #[command(subcommand)]
    pub command: Option<McpCommand>,
    #[arg(short = 'c', long, global = true)]
    pub cwd: Option<PathBuf>,
    #[arg(long, env = "SHADCN_REGISTRY_URL")]
    pub registry: Option<String>,
    #[arg(long, env = "HTTPS_PROXY")]
    pub proxy: Option<String>,
}

/// Subcommands under `shadcn-dioxus mcp`.
#[derive(Subcommand, Debug, Clone)]
pub enum McpCommand {
    Init(McpInitArgs),
}

/// Arguments for `shadcn-dioxus mcp init`.
#[derive(Args, Debug, Clone)]
pub struct McpInitArgs {
    #[arg(long, value_enum)]
    pub client: McpClient,
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,
    #[arg(short = 's', long)]
    pub silent: bool,
}

/// Supported MCP client targets for `shadcn-dioxus mcp init`.
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpClient {
    Claude,
    Cursor,
    Vscode,
    Codex,
    Opencode,
}

/// Arguments for `shadcn-dioxus migrate`.
#[derive(Debug, Clone, Args)]
pub struct MigrateArgs {
    /// Migration name to run (`icons`, `base-color`, or `rtl`).
    pub migration: Option<String>,

    /// List available migrations and exit.
    #[arg(short = 'l', long)]
    pub list: bool,

    /// Source icon library or base color (defaults to `components.json`).
    #[arg(short = 'f', long)]
    pub from: Option<String>,

    /// Target icon library or base color.
    #[arg(short = 't', long)]
    pub to: Option<String>,

    /// Optional file or directory scope override.
    #[arg(short = 'p', long)]
    pub path: Option<PathBuf>,

    /// Preview changes without writing files or updating `components.json`.
    #[arg(long)]
    pub dry_run: bool,

    /// Skip confirmation prompts.
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Suppress non-error output.
    #[arg(short = 's', long)]
    pub silent: bool,

    /// Working directory (defaults to current directory).
    #[arg(short = 'c', long)]
    pub cwd: Option<PathBuf>,
}
