# Wave A3 Exhaustive Feature Ledger: `shadcn-dioxus-cli` Core MVP

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_a3_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4MJTJB2CHKEZB3EY3S7` (`Wave A3`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified 2026-12-02: `cargo test --workspace` 45/45 passed incl. 12 `cli` unit + 5 offline binary E2E tests, `cargo check --workspace` exit 0, 0 warnings; both path-safety conformance audit defects in `build`/`init`/`add` patched and regression-tested; decisions in `docs/DECISION_LOG.md` `DEC-A3-01..04`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/packages/shadcn/src/commands/{init,add,diff,build,info,view,search}.ts`
- `ui/reference/shadcn-ui/packages/shadcn/src/utils/transformers/{transform-menu,transform-font,transform-cleanup}.ts`
- `ui/reference/shadcn-ui/packages/shadcn/src/utils/updaters/{update-css-vars,update-css}.ts`
- `ui/reference/shadcn-ui/packages/shadcn/src/registry/{fetcher,resolver}.ts`
- `ui/reference/shadcn-svelte/packages/cli/src/` (`--no-deps-install`, `--proxy`, `--skip-preflight`)
- Local workspace: `crates/schema`, `crates/registry/assets/shadcn.css`, `xtask`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Lean `crates/cli` Dependencies & Core Engine (`A3.1`)
- `crates/cli/Cargo.toml` (`DEC-A3-01`):
  - Deps: `shadcn-dioxus-schema`, `serde`, `serde_json`, `sha2`, `tw_merge`, `thiserror`, `anyhow`, `clap = { version = "4.5", features = ["derive", "env"] }`, `syn = { version = "2.0", features = ["full", "visit"] }`, `proc-macro2 = { version = "1.0", features = ["span-locations"] }`, `toml_edit = "0.22"`, `ureq = { version = "2", features = ["json"] }`, `similar = "2"`.
  - `[dev-dependencies]`: `tempfile = "3"`.
- `crates/cli/src/lib.rs` (`#![forbid(unsafe_code)]`) exposing clean testable modules:
  1. **`config.rs`**:
     - Load/save `components.json` (`ComponentsJson` from `shadcn-dioxus-schema`), shadow default config when uninitialized (for `view`/`search`), resolve `Aliases` <-> filesystem paths under `src_root` (`crate::components::ui` -> `src/components/ui`, `crate::lib::utils` -> `src/lib/utils.rs`, `crate::components::icons` -> `src/components/icons.rs`, `crate::hooks` -> `src/hooks`), kebab-case -> Rust `snake_case` module file naming (`button-group` -> `button_group.rs`), and enforce `shadcn_dioxus_schema::is_safe_target` on every resolved write path.
  2. **`fetcher.rs` & `resolver.rs`** (`DEC-A3-02`):
     - `RegistryClient`: supports HTTP/HTTPS (`ureq` with optional `--proxy` + env headers via `build_registry_headers`), `file://` URIs, plain local directory paths (`<dir>/styles/<style>/<name>.json` fallback `<dir>/<name>.json`; catalog `<dir>/styles/<style>/registry.json` fallback `<dir>/registry.json` or `<dir>/index.json`), and direct `.json` files.
     - In-memory SHA-256 request cache.
     - `resolve_registry_tree`: BFS transitive fetch of `registryDependencies` with visited-set cycle guard -> `shadcn_dioxus_schema::resolve_topological_order` (Kahn FIFO + `registry:theme`-first) -> `merge_registry_items`.
  3. **`transformers.rs`** (lossless `syn` + `proc-macro2` `span-locations` byte-range pipeline):
     - `transform_import`: rewrites canonical `crate::lib::utils`, `crate::components::icons`, `crate::components::ui::<m>`, `crate::hooks::<m>` to the consumer's `components.json` `aliases`.
     - `transform_menu`: exact `TRANSLUCENT_CLASSES` from `transform-menu.ts:6-7`; replaces `cn-menu-target` with `"dark"` iff `Inverted | InvertedTranslucent` else strips; merges `TRANSLUCENT_CLASSES` via `tw_merge` and strips `cn-menu-translucent` iff `DefaultTranslucent | InvertedTranslucent` else strips.
     - `transform_font`: detects `"--font-heading:"` in project CSS file; replaces `cn-font-heading` with `"font-heading"` if present else strips.
     - `transform_cleanup`: strips any remaining non-preserved `cn-*` tokens (incl. `cn-logical-sides`, `cn-rtl-flip`) and collapses extra whitespace.
  4. **`updaters/`**:
     - `update_cargo.rs` (`DEC-A3-04`): lossless `toml_edit::DocumentMut` updater parsing `"pkg@ver"` specs into `[dependencies]` / `[dev-dependencies]`, never clobbering existing entries, honoring `--no-deps-install`.
     - `update_mod.rs` (`DEC-A3-03`): walks parent directories from written `.rs` file up to `src_root`, creating/appending `pub mod <snake_case>;` idempotently in each `mod.rs` without duplicates.
     - `update_css.rs`: idempotent Tailwind v4 CSS updater ensuring `@custom-variant dark (&:is(.dark *));`, `:root` (`cssVars.light`), `.dark` (`cssVars.dark`), `@theme inline` (`cssVars.theme` + radius/color mappings), and `css` tree upserts without clobbering custom user CSS; overwrites existing vars only when `overwrite_css_vars == true` (theme/style items).
     - `update_files.rs`: safe target check (`is_safe_target`), skip identical files, `--overwrite` control, unified diff via `similar::TextDiff` (powers `--dry-run`, `--diff [path]`, `--view [path]`, and `diff` command).

### 1.2 7 Core MVP CLI Commands (`crates/cli/src/{cli.rs, main.rs, commands/*}`, `A3.2`)
1. **`init` (alias `create`)**:
   - Flags: `[components...]`, `-p/--preset`, `-y/--yes`, `-d/--defaults`, `-f/--force`, `-c/--cwd`, `-s/--silent`, `--style`, `--base-color`, `--css`, `--css-variables`/`--no-css-variables`, `--rtl`, `--no-deps-install`, `--skip-preflight`, `--proxy`, `--registry`, `--components-alias`, `--utils-alias`, `--ui-alias`, `--hooks-alias`, `--lib-alias`.
   - Writes `components.json` (backing up existing on `--force`), writes `SHADCN_BASE_CSS` into configured CSS path, installs `utils` (+ any `[components...]`) via the add pipeline, and wires `mod.rs` + `Cargo.toml`.
2. **`add`**:
   - Flags: `[components...]`, `-y/--yes`, `-o/--overwrite`, `-c/--cwd`, `-a/--all`, `-p/--path`, `-s/--silent`, `--dry-run`, `--diff [path]`, `--view [path]`, `--no-deps-install`, `--skip-preflight`, `--proxy`, `--registry`.
   - `--diff` / `--view` imply `--dry-run` (zero disk mutations); resolves full transitive tree, runs transformer pipeline, updates files + `mod.rs` + `Cargo.toml` + CSS.
3. **`diff`**:
   - Flags: `[component]`, `-c/--cwd`, `--registry`, `--proxy`.
   - Without arg: scans installed files vs registry and lists components with diffs; with arg: prints unified diff via `similar`.
4. **`build` (and `registry build`)**:
   - Flags: `[registry]` (default `./registry.json`), `-o/--output` (default `./public/r`), `-c/--cwd`.
   - Validates `registry.json` via `shadcn-dioxus-schema`, loads file contents, emits `<output>/<name>.json` + `<output>/index.json` for 3rd-party registries.
5. **`info`**:
   - Flags: `-c/--cwd`, `--json`.
   - Reports `Cargo.toml` package name, Dioxus & `monoxus` versions, `components.json` settings, resolved paths, and installed UI modules.
6. **`view`**:
   - Flags: `<items...>`, `-c/--cwd`, `--registry`, `--proxy`.
   - Fetches and prints resolved `RegistryItem` JSON array.
7. **`search` (alias `list`)**:
   - Flags: `[registries...]`, `-c/--cwd`, `-q/--query`, `-t/--type`, `-l/--limit` (100), `-o/--offset` (0), `--json`, `--registry`, `--proxy`.
   - Filters by substring query and `RegistryItemType`, paginates, outputs table or `SearchResults` JSON.

### 1.3 Offline E2E Fixture Integration Tests (`crates/cli/tests/`, `A3.3`)
- Build an offline local-directory registry fixture containing transitive items (`utils`, `icons`, `button-group` -> `separator`, `theme-demo` with `cssVars`/`css`, `menu-demo` with `cn-menu-target`/`cn-menu-translucent`/`cn-font-heading`/`cn-logical-sides`, plus a malicious path-traversal item `../../evil.rs`).
- Exercise the real compiled `shadcn-dioxus` binary (`env!("CARGO_BIN_EXE_shadcn-dioxus")`) in `tempfile::TempDir` projects:
  - `init -y --defaults --registry <dir>` -> `components.json`, `assets/input.css`, `src/lib/utils.rs`, `Cargo.toml` (`tw_merge`) created cleanly.
  - `add button-group --dry-run` / `--diff` / `--view` -> zero disk writes, unified diff printed.
  - `add button-group --no-deps-install` -> files + `src/components/ui/mod.rs` (`pub mod button_group; pub mod separator;`) written, `Cargo.toml` untouched.
  - `add button-group` re-run -> idempotent `mod.rs` (zero duplicate `pub mod`), idempotent `Cargo.toml` (comments preserved, zero duplicate keys).
  - `add menu-demo` with `menuColor: "inverted-translucent"` + `--font-heading:` in CSS -> `cn-menu-target` -> `dark`, `cn-menu-translucent` -> `TRANSLUCENT_CLASSES`, `cn-font-heading` -> `font-heading`, `cn-logical-sides` stripped.
  - `add evil-traversal` -> rejected fail-closed by `is_safe_target` with zero writes outside project root.
  - `diff`, `build`, `info --json`, `view`, `search --query --type --limit --offset --json` all pass.
  - **Real `cargo check` proof**: run `init` + `add utils icons` against `xtask build-registry` output in a temp Cargo crate pointing to workspace deps (or verify generated `.rs` parses cleanly via `syn::parse_file` + matches crate layout).

---

## 2. Failure-Mode Verification Assertions (Task A3.4)

1. `cargo test --workspace` passes all `crates/schema`, `crates/registry`, `xtask`, AND `crates/cli` unit + E2E binary integration tests (exit code 0).
2. `cargo check --workspace` passes with zero errors and zero warnings.
3. E2E fixture test proves `--dry-run`/`--diff`/`--view` never mutate disk, `--no-deps-install` never mutates `Cargo.toml`, re-running `add` produces zero duplicate `pub mod` lines or duplicate `Cargo.toml` deps, and path traversal is rejected fail-closed.
4. Read-only **Wave A3 Conformance Audit** (`a3-auditor`, `gemini-4-neon-high`) confirms PASS against this ledger before Wave A3 commit and closing Phase 1 (`phase-1-gate`).
