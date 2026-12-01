# Wave A1 Exhaustive Feature Ledger: Workspace, Schema, `cn()`, Icons & Dual-Host CSS

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_a1_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8G12WHFM1PVRCCBJNC2E8` (`Wave A1`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified 2026-12-02: `cargo test --workspace` 16/16 passed, `wasm32-unknown-unknown` check exit 0, `native` playground check exit 0, read-only conformance audit PASS with 0 blocking defects; decisions recorded in `docs/DECISION_LOG.md` `DEC-A1-01..05`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/packages/shadcn/src/registry/{schema,address,env,parser,builder,validator,resolver}.ts`
- `ui/reference/shadcn-ui/packages/shadcn/src/utils/is-safe-target.ts`
- `ui/reference/shadcn-ui/packages/shadcn/src/preset/{preset,defaults}.ts` + `preset.test.ts`
- `ui/reference/shadcn-ui/packages/shadcn/src/tailwind.css` + `apps/v4/app/globals.css` + `apps/v4/registry/themes.ts`
- `ui/reference/shadcn-svelte/packages/cli/src/utils/config/schema.ts`
- Local crates: `monoxus v0.2.3`, `ui-sdk v0.2.3`, `dioxus 0.8.0-alpha.4`, `oxidase 0.4.11`, `blitz techton-main-v0.3.13`, `tw_merge 0.1`, Lucide v1.14.0 (ISC License)

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Cargo Workspace & Dependency Alignment (Task A1.1)
- Convert `ui/shadcn-dioxus/Cargo.toml` into a Cargo workspace:
  - `resolver = "2"`
  - `members = [".", "crates/schema", "crates/registry", "crates/cli", "xtask"]`
  - `default-members = [".", "crates/schema", "crates/registry", "crates/cli", "xtask"]`
  - `exclude = ["site"]`
  - `[workspace.package]`: `edition = "2024"`, `license = "MIT"`, `repository/homepage/documentation` pointing to `shadcn-dioxus`.
  - `[workspace.dependencies]`: `dioxus = "0.8.0-alpha.4"`, `monoxus = "0.2.3"`, `oxidase = "0.4.11"`, `serde = "1.0"`, `serde_json = "1.0"`, `schemars = "0.8"` (or `"1.0"` — verify clean compile), `thiserror = "2.0"`, `sha2 = "0.10"`, `tw_merge = "0.1"`.
  - `[profile.dev]`: `debug = "line-tables-only"`, `[profile.dev.package."*"] opt-level = 3, debug = false` (matching `monoxus/Cargo.toml:67-72`).
  - `[patch.crates-io]`: align `blitz-*` and `dioxus-native*` to `git = "https://github.com/techton7/blitz.git", tag = "techton-main-v0.3.13"` (matching `monoxus/Cargo.toml:74-80`).
- Preserve root package `shadcn-dioxus` (`src/lib.rs`, `examples/playground/main.rs`, `tests/gui/gui.toml`), re-exporting `shadcn_dioxus_registry` (`pub use shadcn_dioxus_registry::*;`) and existing `Button` scaffold so `examples/playground` compiles on both Web (`wasm32-unknown-unknown`) and Native (`--features native`).
- Scaffold compiling `crates/cli` (`shadcn-dioxus-cli`, bin `shadcn-dioxus`, Wave A3 target) and `xtask` (`publish = false`, Wave A2 target).

### 1.2 `crates/schema` (`shadcn-dioxus-schema`, Task A1.2)
Zero-I/O, `#![forbid(unsafe_code)]`, WASM-safe crate covering the complete `shadcn-ui` + `shadcn-svelte` registry protocol:
1. **`config.rs` (`ComponentsJson`)**:
   - `$schema: Option<String>`, `style: String` (default `"nova"`), `tailwind: TailwindConfig { css, base_color, css_variables (default true), prefix }`, `icon_library: Option<String>` (default `"lucide"`), `rtl: bool` (default `false`), `menu_color: MenuColor` (`Default | Inverted | DefaultTranslucent | InvertedTranslucent`), `menu_accent: MenuAccent` (`Subtle | Bold`), `aliases: Aliases { components, utils, ui, lib, hooks, src_root }`, `registries: BTreeMap<String, RegistryConfigItem>`.
   - `RegistryConfigItem` (`#[serde(untagged)]`): `Simple(String)` | `Advanced { url, params, headers }`.
   - Validation: namespace key matches `^@[A-Za-z0-9](?:[A-Za-z0-9-_]*[A-Za-z0-9])?$`, registry URL template MUST contain `{name}`.
2. **`registry.rs` (`Registry`, `RegistryItem`, `RegistryItemType`, `CssTree`, `FontSpec`)**:
   - All 14 `RegistryItemType` variants: `RegistryLib`, `RegistryBlock`, `RegistryComponent`, `RegistryUi`, `RegistryHook`, `RegistryPage`, `RegistryFile`, `RegistryTheme`, `RegistryStyle`, `RegistryItem`, `RegistryBase`, `RegistryFont`, `RegistryExample`, `RegistryInternal` (exact `"registry:*"` serde renames).
   - `RegistryItemFile { path, content, r#type, target }` with validator enforcing `target.is_some()` when `type` is `registry:file` or `registry:page`.
   - `RegistryItemCssVars { theme, light, dark }`, recursive `CssTree = BTreeMap<String, CssValue>`, `FontSpec` (`provider = "google"`), `RegistryItem` (validating `font.is_some()` for `registry:font`, optional `config` for `registry:base`), `Registry { $schema, name, homepage, include, items, pagination }`, `SearchResults`.
3. **`safety.rs` (`is_safe_target`)**:
   - Exact port of `is-safe-target.ts:3-98`: null-byte rejection, iterative percent-decoding catching double-encoding (`%252e%252e%252f`) & malformed `%`, `\` -> `/` normalization, catch-all bracket stripping (`[...slug]`), `..` / control-char / `~/../` / Windows drive-letter rejection, root containment check, allowing `""` and `"."`.
4. **`address.rs` & `env.rs`**:
   - Exact 5-tier address precedence (`Url`, `File` (`*.json`), `Namespace` (`@ns/item`), `GitHub` (`owner/repo/item[#ref]` with strict owner/repo/ref validation — invalid `#ref` errors, never falls through), `Shadcn` default).
   - `${ENV_VAR}` extraction (`[A-Za-z0-9_]+`, preserving order), fail-closed missing env check, expansion, query-param empty omission, and `should_include_header` template-without-vars check (e.g. `"Bearer ${MISSING}"` omitted).
5. **`preset.rs` (V1 40-bit & V2 51-bit Base62 Codec)**:
   - Exact Base62 alphabet (`0-9A-Za-z`), V1 (`"a"`, 40-bit, 8 fields) & V2 (`"b"`, 51-bit, 10 fields), exact ordered lookup tables (`menuColor` 4, `menuAccent` 2, `radius` 5, `font` 26, `iconLibrary` 5, `theme` 25, `baseColor` 8, `style` 8, `chartColor` 25, `fontHeading` 27), V1 `chartColor` compatibility map, out-of-range fallback to index 0, `is_preset_code`.
   - Verified against all 5 upstream test vectors (`b0`, `b4rvdY0k5R`, `b4xFeBLg4O`, `b4DyUxJfIn`, `a0`, `aurkBCL`).
6. **`resolver.rs` (Kahn Topological Sort & Deep Merge)**:
   - `name::sha256(source)[0..8]` node hashing, exact dependency edge matching + item-name fallback, FIFO Kahn topo-sort, explicit `cyclic_items` reporting, post-Kahn stable `registry:theme`-first sort, recursive deep-merge for `cssVars`/`css`/`envVars`, concatenation for `dependencies`/`devDependencies`/`docs`, and last-one-wins path deduplication for `files`.
7. **`json_schema.rs`**:
   - Emit JSON Schema strings via `schemars` for `ComponentsJson`, `Registry`, and `RegistryItem`.

### 1.3 `crates/registry` Foundation (`utils::cn()`, `ui::icons`, Base CSS Tokens, Task A1.3)
1. **`lib/utils.rs` (`cn`)**:
   - Facade `pub fn cn<I, S>(inputs: I) -> String` + `pub fn cn2(base: &str, extra: Option<&str>) -> String` backed by `tw_merge = "0.1"` (default features).
   - Helper `pub fn merge_classes(parts: &[&str]) -> String` filtering empty/whitespace inputs before merging.
2. **`ui/icons.rs` (19 Authentic Lucide v1.14.0 Pure RSX `<svg>` Icons, ISC License)**:
   - Shared `IconProps { class: Option<String>, attributes: Vec<Attribute> }`, explicit `xmlns`, `view_box="0 0 24 24"`, `fill="none"`, `stroke="currentColor"`, `stroke_width="2"`, `stroke_linecap="round"`, `stroke_linejoin="round"`, `aria_hidden="true"`, no hardcoded `width`/`height` attrs (Blitz `usvg` + Tailwind `size-*` clean sizing).
   - 16 Core Chrome Icons: `ArrowDown`, `Check`, `ChevronDown`, `ChevronLeft`, `ChevronRight`, `ChevronUp`, `CircleCheck`, `Info`, `Loader2`, `Minus`, `MoreHorizontal`, `OctagonX`, `PanelLeft`, `Search`, `TriangleAlert`, `X`.
   - 3 Utility/Demo Icons: `Circle`, `GripVertical`, `ChevronsUpDown`.
3. **Canonical Tailwind v4 + `monoxus v0.2.3` + Blitz Dual-Host CSS (`crates/registry/assets/shadcn.css`)**:
   - Canonical `neutral` OKLCH `:root` & `.dark` tokens + `--destructive-foreground`.
   - `@theme inline` radii, font vars, semantic color mappings, `--animate-{accordion-down,accordion-up,caret-blink}`, `@keyframes` (`accordion-down`/`accordion-up` consuming `--radix-accordion-content-height` with `--monoxus-accordion-content-height` fallback, `caret-blink`).
   - Full `monoxus v0.2.3`-aligned `@custom-variant` set (`dark`, `data-open`, `data-closed`, `data-checked`, `data-unchecked`, `data-selected`, `data-highlighted`, `data-placeholder`, `data-disabled`, `data-invalid`, `data-active`, `data-horizontal`, `data-vertical`, `style-{vega..rhea}`).
   - `@utility no-scrollbar` and `@layer base`.
   - Embeddable constant `pub const SHADCN_BASE_CSS: &str = include_str!("../assets/shadcn.css");` for CLI `init` and `site/` reuse.
   - Explicit Blitz v0.3.13 CSS Guardrails documented in module docs: no load-bearing `:has()`, `@container`, `@starting-style`, `field-sizing`, `animation-timeline: scroll()`, or `backdrop-filter`-only legibility.
4. **Preserve Existing `Button` Scaffold**:
   - Keep `shadcn_dioxus::Button` / `ButtonProps` working without breaking `examples/playground` or `tests/gui/gui.toml` (full shadcn `Button` variants/sizes land in Wave B1).

---

## 2. Failure-Mode Verification Assertions (Task A1.4)

1. **Workspace Dual-Target Compile**: `cargo check --workspace` (host), `cargo check --workspace --target wasm32-unknown-unknown` (excluding native-only bins if needed; `shadcn-dioxus-schema`, `shadcn-dioxus-registry`, `shadcn-dioxus` MUST pass `wasm32-unknown-unknown`), and `cargo check -p shadcn-dioxus --features native --example playground`.
2. **`crates/schema` Failure-Mode Unit Tests**:
   - Double-encoded traversal (`%252e%252e%252f`), null byte, malformed `%zz`, `~/../`, Windows drive mismatch rejected by `is_safe_target`; catch-all `pages/[[...slug]].tsx` and `~/foo.json` accepted.
   - Invalid GitHub `#ref` (leading `-`, whitespace, control char) returns `Err`, never falls through to `Shadcn`.
   - `should_include_header` omits `"Bearer ${MISSING}"` and retains `"Bearer ${TOKEN}"` when set; `validate_registry_config` fails closed on missing vars.
   - All 6 Base62 V1/V2 preset vectors (`b0`, `b4rvdY0k5R`, `b4xFeBLg4O`, `b4DyUxJfIn`, `a0`, `aurkBCL`) round-trip bit-identically; out-of-range bit indices fall back to index 0.
   - Kahn resolver sorts dependencies before dependents, puts `registry:theme` first stably, handles duplicate names from distinct sources, reports cyclic items without panicking, and deep-merges `cssVars`/`css`/last-one-wins `files`.
   - JSON Schema emission succeeds for `ComponentsJson`, `Registry`, `RegistryItem`.
3. **`utils::cn()` Tailwind v4 Failure-Mode Unit Tests**:
   - Resolves `shadow-xs shadow-md` -> `shadow-md`, `outline-hidden outline` -> `outline`, `bg-linear-to-r bg-linear-to-b` -> `bg-linear-to-b`, `rounded-4xl rounded-md` -> `rounded-md`, trailing `!` (`px-2! px-4!`).
   - Preserves unparsed v4 tokens (`w-(--sidebar-width)`, `has-[>svg]:px-3`, `group-data-[disabled=true]:opacity-50`) without panicking or dropping classes.
4. **`ui/icons.rs` & `SHADCN_BASE_CSS` Contract Tests**:
   - Assert all 19 icon components compile and render valid `<svg>` VNodes (`viewBox="0 0 24 24"`, `aria-hidden="true"`, no `width="24"` hardcoding).
   - Assert `SHADCN_BASE_CSS` contains required `@custom-variant` `:not([*="false"])` guards, `:root`/`.dark` OKLCH tokens, and zero `@starting-style` or `animation-timeline: scroll()` rules.
5. **Read-Only Conformance Audit**: Independent audit comparing implementation + test evidence against every requirement in this ledger before committing and marking `01M8S8G` `done`.
