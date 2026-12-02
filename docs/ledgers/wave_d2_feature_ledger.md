---
title: Wave D2 Exhaustive Feature Ledger — MCP Server, RTL Transform, Multi-Icon & Templates
spec_uid: 01M8S8HX8YCKVYP3T3ZNK1B4YB
phase: Phase 4 (track-d-cli-ecosystem)
status: contract-implemented
---

# Wave D2 Exhaustive Feature Ledger (`crates/cli`)

Authoritative feature surface for `01M8S8HX8YCKVYP3T3ZNK1B4YB` covering the 7-tool MCP stdio server, `mcp init` client config writer, 38-rule `transform_rtl` + `cn-rtl-flip`, 5-pack `transform_icons`, `migrate` (`icons`, `base-color`, `rtl`), and Dioxus project starter templates (`init --template web|fullstack|native`).

## Scope & Reference Sources

- **Surface SSoT**: `ui/reference/shadcn-ui/packages/shadcn/src/mcp/{index.ts,utils.ts}`, `src/commands/mcp.ts`, `src/utils/transformers/{transform-rtl.ts,transform-icons.ts}`, `src/commands/migrate.ts`.
- **Dioxus Workspace Core**: `crates/cli/src/{cli.rs,lib.rs,transformers.rs,fetcher.rs,config.rs,commands/}` and `crates/registry/src/icons.rs`.
- **Decision References**: `DEC-D2-01`, `DEC-D2-02`, `DEC-D2-03`, `DEC-D2-04` in `docs/DECISION_LOG.md`.

## Exhaustive Feature Matrix

| ID | Feature / Surface | Target Module(s) | Ownership | Status | Verification Proof |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `D2-F01` | MCP JSON-RPC 2.0 dual-framing stdio transport (NDJSON + `Content-Length:`) with strict stdout purity | `crates/cli/src/mcp/{transport.rs,protocol.rs}` | `d2-mcp-impl` | `[contract-implemented]` | Unit tests (`mcp::tests`) + subprocess `mcp_e2e.rs` |
| `D2-F02` | MCP lifecycle (`initialize`, `notifications/initialized`, `ping`, `logging/setLevel`, `tools/list`, `tools/call`) + `notifications/message` auth/registry diagnostics | `crates/cli/src/mcp/server.rs` | `d2-mcp-impl` | `[contract-implemented]` | Unit tests (`mcp::tests`) + subprocess `mcp_e2e.rs` |
| `D2-F03` | All 7 MCP tools (`get_project_registries`, `list_items_in_registries`, `search_items_in_registries`, `view_items_in_registries`, `get_item_examples_from_registries`, `get_add_command_for_items`, `get_audit_checklist`) | `crates/cli/src/mcp/tools.rs`, `commands/mcp.rs` | `d2-mcp-impl` | `[contract-implemented]` | Subprocess stdio E2E test (`crates/cli/tests/mcp_e2e.rs`) |
| `D2-F04` | `shadcn-dioxus mcp init --client <claude\|cursor\|vscode\|codex\|opencode>` idempotent JSON/TOML config writer | `crates/cli/src/mcp/init.rs`, `commands/mcp.rs` | `d2-mcp-impl` | `[contract-implemented]` | Subprocess E2E test (`crates/cli/tests/mcp_e2e.rs`) |
| `D2-F05` | 38-rule `transform_rtl` + companion rules (`translate-x`, `space-x`/`divide-x`, `cursor-w/e-resize`, `data-[side=inline-start/end]` slides, `cn-rtl-flip` -> `rtl:rotate-180`, `ltr:`/`rtl:` & `data-[side=left/right]` guards) | `crates/cli/src/transform_rtl.rs`, `transformers.rs` | `d2-rtl-icons-impl` | `[contract-implemented]` | Unit tests covering all 38 rules + companion rules |
| `D2-F06` | Multi-pack `transform_icons` (`lucide`, `tabler`, `hugeicons`, `phosphor`, `remixicon`) regenerating all 22 `icons.rs` components with pack marker | `crates/cli/src/transform_icons.rs`, `transformers.rs` | `d2-rtl-icons-impl` | `[contract-implemented]` | Unit tests + `syn::parse_file` + E2E test |
| `D2-F07` | `shadcn-dioxus migrate <icons\|base-color\|rtl>` (`--list`, `--from`, `--to`, `--path`, `--dry-run`, `--yes`) | `crates/cli/src/commands/migrate.rs`, `cli.rs` | `d2-rtl-icons-impl` | `[contract-implemented]` | E2E tests (`cli_e2e.rs`) |
| `D2-F08` | Dioxus project starter templates (`init --template <web\|fullstack\|native>`) scaffolding `Cargo.toml`, `Dioxus.toml`, `src/main.rs` safely | `crates/cli/src/commands/init.rs`, `cli.rs` | `d2-rtl-icons-impl` | `[contract-implemented]` | E2E tests (`cli_e2e.rs`) |

## Locked Disjoint Interface Contract (`d2-mcp-impl` <-> `d2-rtl-icons-impl`)

1. `crates/cli/src/cli.rs` (owned by `d2-rtl-icons-impl`):
   ```rust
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

   #[derive(Subcommand, Debug, Clone)]
   pub enum McpCommand {
       Init(McpInitArgs),
   }

   #[derive(Args, Debug, Clone)]
   pub struct McpInitArgs {
       #[arg(long, value_enum)]
       pub client: McpClient,
       #[arg(short = 'c', long)]
       pub cwd: Option<PathBuf>,
       #[arg(short = 's', long)]
       pub silent: bool,
   }

   #[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
   pub enum McpClient {
       Claude,
       Cursor,
       Vscode,
       Codex,
       Opencode,
   }
   ```
2. `crates/cli/src/commands/mcp.rs` (owned by `d2-mcp-impl`):
   - `pub fn run(args: crate::cli::McpArgs) -> anyhow::Result<()>`
3. `crates/cli/src/lib.rs` (owned by `d2-rtl-icons-impl`):
   - Declares `pub mod mcp;`, `pub mod transform_icons;`, `pub mod transform_rtl;`.

## Explicit Divergences & Deferred Items

- **Pure-Rust 5-pack SVG icon regeneration**: Rather than importing 5 external React/JS or unavailable Rust icon crates, `transform_icons` regenerates `src/components/icons.rs` with authentic SVG geometry per pack while keeping all 22 component names and `IconProps` identical so installed UI components always compile with zero extra crates.
- **MCP server key `"shadcn-dioxus"`**: Client configs register `"shadcn-dioxus"` invoking `shadcn-dioxus mcp` directly (no `npx`) to avoid colliding with React `"shadcn"` in polyglot repositories.
