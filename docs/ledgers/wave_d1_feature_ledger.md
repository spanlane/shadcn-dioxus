---
title: Wave D1 Exhaustive Feature Ledger — CLI Ecosystem Commands
spec_uid: 01M8S8HX8KHG6KEVQCMAPDV29M
phase: Phase 4 (track-d-cli-ecosystem)
status: contract-implemented
---

# Wave D1 Exhaustive Feature Ledger (`crates/cli`)

Authoritative feature surface for `01M8S8HX8KHG6KEVQCMAPDV29M` covering CLI ecosystem commands (`apply`, `preset`, `registry add/validate`, `docs`, `update`), authenticated `${ENV_VAR}` & GitHub `owner/repo[#ref]` registry resolution, `transform_tw_prefixes`, `update_fonts`, and `update_env_vars`.

## Scope & Reference Sources

- **Surface SSoT**: `ui/reference/shadcn-ui/packages/shadcn/src/commands/` (`apply`, `docs`, `registry`, `diff`/`update`), `ui/reference/shadcn-ui/packages/shadcn/src/utils/transformers/transform-tw-prefix.ts`, `transform-font.ts`, `updaters/update-env-vars.ts`.
- **Dioxus Workspace Core**: `crates/schema/src/{preset.rs,themes.rs,env.rs,address.rs,config.rs,registry.rs}` and `crates/cli/src/{cli.rs,fetcher.rs,transformers.rs,updaters/,commands/}`.
- **Decision References**: `DEC-D1-01`, `DEC-D1-02`, `DEC-D1-03`, `DEC-D1-04` in `docs/DECISION_LOG.md`.

## Exhaustive Feature Matrix

| ID | Feature / Surface | Target Module(s) | Ownership | Status | Verification Proof |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `D1-F01` | Default-registry `${ENV_VAR}` fail-closed validation (`validate_registry_config` on `--registry` / `SHADCN_REGISTRY_URL`) | `crates/cli/src/fetcher.rs` | `d1-core-impl` | `[contract-implemented]` | Unit test (`fetcher::tests`) |
| `D1-F02` | `#![forbid(unsafe_code)]`-safe `RegistryClient::with_env_overrides` & `with_github_raw_base` + `pub fn fetch_text` | `crates/cli/src/fetcher.rs` | `d1-core-impl` | `[contract-implemented]` | Unit tests (`fetcher::tests`) |
| `D1-F03` | GitHub `owner/repo[#ref]` catalog & styled item resolution (`styles/{style}/{item}.json` fallback + optional `GITHUB_TOKEN`) | `crates/cli/src/fetcher.rs` | `d1-core-impl` | `[contract-implemented]` | Unit tests (`fetcher::tests`) |
| `D1-F04` | `transform_tw_prefixes` (Pass 5) with Tailwind v4 variant-chain parsing + `LiteralCollector` class-context scoping | `crates/cli/src/transformers.rs` | `d1-core-impl` | `[contract-implemented]` | Unit tests (`transformers::tests`) |
| `D1-F05` | `update_fonts` (`update_fonts_for_preset`, `update_fonts_from_items`, `transform_fonts_css`) with idempotent `@import` ordering & `@theme inline` upsert | `crates/cli/src/updaters/update_fonts.rs`, `update_css.rs`, `mod.rs` | `d1-core-impl` | `[contract-implemented]` | Unit tests (`update_fonts::tests`) |
| `D1-F06` | `update_env_vars` (`resolve_env_file_path`, `update_env_vars`, `transform_env_content`) preserving comments, formatting, and existing keys | `crates/cli/src/updaters/update_env_vars.rs`, `mod.rs` | `d1-core-impl` | `[contract-implemented]` | Unit tests (`update_env_vars::tests`) |
| `D1-F07` | Wire `ResolvedTree.fonts` & `ResolvedTree.env_vars` into `commands/add.rs` | `crates/cli/src/commands/add.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`cli_e2e.rs`) |
| `D1-F08` | `apply [preset] \| --preset <code\|url> [--only theme\|font] [--dry-run] [--yes]` updating `components.json`, CSS tokens, and Google Fonts idempotently | `crates/cli/src/commands/apply.rs`, `cli.rs`, `init.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`e2e_apply_preset_code_only_flags_and_dry_run`) |
| `D1-F09` | `preset decode \| resolve \| encode \| url \| open` aligned with Wave C2 V1 (`a*`) & V2 (`b*`) Base62 codec + `v1_chart_color_for_base` | `crates/cli/src/commands/preset.rs`, `cli.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`e2e_preset_decode_resolve_encode_url_open`) |
| `D1-F10` | `registry add <@ns> <url> [--header] [--param] [--force]` extending existing `Command::Registry` | `crates/cli/src/commands/registry.rs`, `cli.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`e2e_registry_add_and_validate`) |
| `D1-F11` | `registry validate [target] [--json]` supporting local JSON/dir, `@namespace`, GitHub `owner/repo[#ref]`, `is_safe_target`, and fail-closed `${ENV_VAR}` check | `crates/cli/src/commands/registry.rs`, `cli.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`e2e_registry_add_and_validate`) |
| `D1-F12` | `docs <component> [--base-url] [--source] [--raw] [--json]` with path-traversal rejection and structured markdown parsing | `crates/cli/src/commands/docs.rs`, `cli.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`e2e_docs_local_source_raw_and_json`) |
| `D1-F13` | `update [items...] [--all] [--dry-run] [--yes] [--no-deps-install]` reusing `diff.rs` discovery + `plan_file_updates` / `apply_file_updates` | `crates/cli/src/commands/update.rs`, `cli.rs` | `d1-cmds-impl` | `[contract-implemented]` | E2E test (`e2e_update_dry_run_and_apply`) |

## Explicit Divergences & Deferred Items

- **Interactive TUI prompts in non-TTY / CI**: `apply`, `update`, and `preset open --print-only` never block on stdin in non-TTY runs; `--yes` / `--dry-run` / `--print-only` provide deterministic non-interactive execution.
- **No external runtime dependency for Google Fonts**: Fonts are applied via CSS `@import url("https://fonts.googleapis.com/css2?...")` and `@theme inline` declarations rather than Next.js `next/font` JS imports, matching Dioxus dual-host Web + Blitz styling.
- **Deferred to Wave D2**: MCP server (`shadcn-dioxus mcp`), 38-rule RTL transform (`transform_rtl`), multi-icon library transform, and `init --template`.

## Disjoint Shared-Interface Contract (`d1-core-impl` <-> `d1-cmds-impl`)

1. `fetcher.rs`:
   - `RegistryClient::with_env_overrides(mut self, overrides: BTreeMap<String, String>) -> Self`
   - `RegistryClient::with_github_raw_base(mut self, base: impl Into<String>) -> Self`
   - `RegistryClient::fetch_text(&mut self, target: &str, headers: &BTreeMap<String, String>) -> Result<String>`
2. `updaters/update_fonts.rs` (re-exported via `updaters::*`):
   - `pub struct FontUpdateReport { pub updated_content: String, pub changed: bool, pub written: bool, pub import_url: Option<String> }`
   - `pub fn update_fonts_for_preset(css_path: &Path, font: &str, font_heading: &str, dry_run: bool) -> Result<FontUpdateReport>`
   - `pub fn update_fonts_from_items(css_path: &Path, font_items: &[RegistryItem], dry_run: bool) -> Result<FontUpdateReport>`
   - `pub fn transform_fonts_css(existing: &str, import_url: Option<&str>, theme_font_vars: &BTreeMap<String, String>) -> String`
3. `updaters/update_env_vars.rs` (re-exported via `updaters::*`):
   - `pub struct EnvUpdateReport { pub env_path: PathBuf, pub added: Vec<(String, String)>, pub skipped_existing: Vec<String>, pub created: bool, pub written: bool }`
   - `pub fn resolve_env_file_path(project_root: &Path) -> PathBuf`
   - `pub fn update_env_vars(env_path: &Path, env_vars: &BTreeMap<String, String>, dry_run: bool) -> Result<EnvUpdateReport>`
   - `pub fn transform_env_content(existing: &str, env_vars: &BTreeMap<String, String>) -> (String, Vec<(String, String)>, Vec<String>)`
4. `transformers.rs`:
   - `pub fn apply_tw_prefix(classes: &str, prefix: &str) -> String`
