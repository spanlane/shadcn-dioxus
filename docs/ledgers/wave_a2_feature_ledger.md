# Wave A2 Exhaustive Feature Ledger: 8-Style `.cn-*` Compiler & `xtask build-registry`

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_a2_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4KP3MYJHVZB71KD3VAJ` (`Wave A2`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified 2026-12-02: `cargo test --workspace` 28/28 passed incl. 12 `xtask` tests, `xtask audit-styles` 3,361 rules / 32 normalized disabled / 32 relative oklch, `xtask build-registry` 8 styles x 3 items + 7 base colors + 24 themes + 3 JSON schemas exit 0, conformance audit defects fixed & re-verified; decisions in `docs/DECISION_LOG.md` `DEC-A2-01..05`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/apps/v4/registry/styles/style-{vega,nova,maia,lyra,mira,luma,sera,rhea}.css` (416–422 `.cn-*` rules each)
- `ui/reference/shadcn-ui/packages/shadcn/src/styles/{create-style-map,transform-style-map}.ts`
- `ui/reference/shadcn-ui/apps/v4/scripts/build-registry.mts` & `apps/v4/registry/{base-colors,themes,colors}.ts`
- `ui/reference/shadcn-svelte/docs/scripts/build-registry.ts`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Vendored 8-Style CSS Assets, Catalog Manifest & `xtask` Dependencies (Task A2.1)
- Copy all 8 authoritative upstream style sheets verbatim into `crates/registry/styles/`:
  - `style-vega.css`, `style-nova.css`, `style-maia.css`, `style-lyra.css`, `style-mira.css`, `style-luma.css`, `style-sera.css`, `style-rhea.css`.
- Create `crates/registry/registry.json` initial first-party catalog containing Wave A1 items (`utils` [`registry:lib`], `icons` [`registry:component`], `styles` [`registry:style`]) so `xtask build-registry` executes end-to-end immediately and seamlessly scales as Waves B1–B6 add items.
- Wire `xtask/Cargo.toml` dependencies (`shadcn-dioxus-schema`, `syn = { version = "2", features = ["full", "visit"] }`, `proc-macro2 = { version = "1", features = ["span-locations"] }`, `cargo_metadata = "0.19"`, `tw_merge = { workspace = true }`, `serde`, `serde_json`, `clap = { version = "4", features = ["derive"] }`, `anyhow = "1"`, `walkdir = "2"`).

### 1.2 8-Style `.cn-*` Parser, Lossless Rust Expander & Blitz Auditor (`xtask/src/style_compiler.rs`, Task A2.2)
1. **`StyleMap` CSS Parser**:
   - Strip `/* ... */` block comments.
   - Parse rules inside `.style-<name> { ... }`: match exact plain selectors `^\.(cn-[A-Za-z0-9_-]+)$` (`DEC-A2-01`), ignoring pseudo-qualified selectors (`style-vega.css:260` `.cn-card-content:has(...)`) while recording skipped selectors for `audit-styles`.
   - Extract `@apply ...;` Tailwind utility body; if duplicate keys occur, prepend later rules (`"{new} {existing}"`) matching `create-style-map.ts:52-54`.
   - Normalize `monoxus v0.2.3` presence selectors (`DEC-A2-02`): `data-[invalid=true]:` -> `data-invalid:`, `group-data-[disabled=true]:` -> `group-data-disabled:`.
2. **Allowlisted Runtime/CLI Markers (5)**:
   - `cn-menu-target`, `cn-menu-translucent`, `cn-rtl-flip`, `cn-font-heading`, `cn-logical-sides`.
   - Never strip or expand allowlisted markers during build-time style expansion.
3. **Lossless Rust `syn` + `rsx!` Expander (`DEC-A2-03`)**:
   - Parse `.rs` source with `syn::parse_file`.
   - Walk both AST `LitStr` expressions AND recursively walk `syn::Macro.tokens` (`TokenTree::Group` / `TokenTree::Literal` parsed as `syn::LitStr`) while skipping attribute literals (`#[doc = ...]`, `#[cfg(...)]`, `#[props(...)]`).
   - Only process string literals containing a `\bcn-[\w-]+\b` token.
   - Split Dioxus `{...}` format interpolations safely so static class segments around `{expr}` are expanded independently:
     - Separate allowlisted `cn-*` tokens, matched style `cn-*` tokens (expanded via `StyleMap`), unmatched non-allowlisted `cn-*` tokens (stripped), and non-`cn-*` component classes.
     - Merge expanded style classes FIRST, then component-authored classes SECOND via `tw_merge::merge::tw_merge_slice(&[expanded, existing])`, preserving allowlisted markers, collapsing whitespace.
   - Apply edits via reverse-sorted `Span::byte_range()` splices on the original source `&str`, preserving comments, raw string formatting, and `rsx!` indentation.
   - Post-expansion fail-closed verifier (`DEC-A2-05`): assert zero non-allowlisted `\bcn-[\w-]+\b` tokens remain inside any expanded string literal.
4. **Blitz-Unsafe Style Auditor (`audit_style_css`)**:
   - Report per-style counts of `has-*` / `:has(`, `oklch(from ...)`, `backdrop-blur*`, normalized `data-[invalid=true]` / `group-data-[disabled=true]`, and skipped pseudo-qualified selectors across all 8 styles.

### 1.3 `syn` Dependency Extractor, Import Canonicalizer & `public/r/` Emitter (`xtask/src/{dep_extractor,themes_colors,builder,main}.rs`, Task A2.3)
1. **Rust Import Canonicalizer & Dep Extractor (`dep_extractor.rs`)**:
   - Walk `syn::ItemUse`, `syn::ExprPath`, `syn::TypePath` via lossless byte-range edits (`DEC-A2-04`):
     - `crate::utils` -> `crate::lib::utils` (records `registryDependency: "utils"`)
     - `crate::icons` -> `crate::components::icons` (records `registryDependency: "icons"`)
     - `crate::ui::<mod>` -> `crate::components::ui::<mod>` (records `registryDependency: kebab_case(<mod>)`)
     - `crate::hooks::<mod>` -> `crate::hooks::<mod>` (records `registryDependency: kebab_case(<mod>)`)
     - `crate::lib::<mod>` -> `crate::lib::<mod>`
   - Extract external Cargo crate `dependencies` by intersecting top-level non-`crate`/`self`/`super`/`std`/`core`/`alloc`/`dioxus` path roots with `cargo_metadata` resolved packages for `shadcn-dioxus-registry` (mapping `snake_case` crate idents to Cargo package names + version specifiers like `"monoxus@0.2.3"`, `"tw_merge@0.1"`).
   - Exclude self-references; sort and deduplicate `dependencies` and `registryDependencies`.
2. **Themes & Base Colors Dataset (`themes_colors.rs`)**:
   - Author structured dataset for the 7 canonical base colors (`neutral`, `stone`, `zinc`, `mauve`, `olive`, `mist`, `taupe`) and 24 themes (matching `apps/v4/registry/{base-colors,themes}.ts`) to emit `colors/index.json`, `colors/<baseColor>.json`, and `themes/<name>.json`.
3. **Registry Artifact Builder (`builder.rs` + `main.rs`)**:
   - CLI subcommands:
     - `cargo run -p xtask -- build-registry [--output site/public/r] [--styles all|vega,nova,...]`
     - `cargo run -p xtask -- audit-styles`
   - Validate entire catalog via `shadcn_dioxus_schema::resolve_topological_order` (fail closed if `cyclic_items` is non-empty!).
   - Emit deterministic sorted JSON artifacts:
     - `<output>/index.json` (sorted array of `RegistryItem` with `{ path, type }` only, no `content`)
     - `<output>/styles/index.json` (array of `{ name, label }` for all 8 styles)
     - `<output>/styles/<style>/registry.json` (full `Registry` catalog without `files[].content`)
     - `<output>/styles/<style>/<item>.json` (full `RegistryItem` with `$schema`, expanded & import-canonicalized `files[].content`, extracted `dependencies` & `registryDependencies`)
     - `<output>/colors/index.json` & `<output>/colors/<baseColor>.json` (7 base colors)
     - `<output>/themes/<name>.json` (24 themes)
     - `<output>/registries.json` (`{"@shadcn-dioxus": "https://shadcn-dioxus.com/r/styles/{style}/{name}.json"}`)
     - `<output>/../schema/{components,registry,registry-item}.json` (from `shadcn_dioxus_schema::json_schema`).

---

## 2. Failure-Mode Verification Assertions (Task A2.4)

1. **8-Style Parse Proof**: Unit test parses ALL 8 vendored `crates/registry/styles/style-*.css` files, asserting 415–423 rules per style, zero parse errors, `style-vega.css:260` pseudo-qualified rule skipped cleanly, and `data-[invalid=true]:` / `group-data-[disabled=true]:` normalized.
2. **Lossless `rsx!` + `{...}` Expansion Proof**: Unit tests prove:
   - `.cn-*` tokens inside `rsx! { div { class: "cn-button px-8 {extra}" } }` expand with `tw_merge` (`px-8` overrides style padding), preserve `{extra}`, preserve comments and raw strings, and strip unmatched non-allowlisted `cn-*` tokens.
   - All 5 allowlisted CLI markers (`cn-menu-target`, `cn-menu-translucent`, `cn-rtl-flip`, `cn-font-heading`, `cn-logical-sides`) survive untouched.
   - Attribute literals (`#[doc = "cn-button"]`, `#[cfg(...)]`) are NOT mutated.
3. **`syn` Import & Dep Extraction Proof**: Unit tests prove `crate::utils`, `crate::icons`, `crate::ui::button_group`, `crate::hooks::use_mobile`, and external `monoxus::Dialog::Root` rewrite to canonical alias paths and produce exact `registryDependencies` (`["button-group", "icons", "use-mobile", "utils"]`) + Cargo `dependencies` (`["monoxus"]`), excluding self-deps.
4. **End-to-End `xtask` Build Proof**:
   - `cargo test -p xtask` passes all unit & snapshot tests.
   - `cargo run -p xtask -- audit-styles` prints full 8-style Blitz audit table (exit 0).
   - `cargo run -p xtask -- build-registry --output target/test-r` generates valid JSON for all 8 styles + `index.json` + `colors/` + `themes/` + `schema/`, and every emitted `styles/<style>/<item>.json` round-trips cleanly through `shadcn_dioxus_schema::RegistryItem` with zero leaked non-allowlisted `cn-*` tokens.
5. **Read-Only Conformance Audit**: Independent `a2-auditor` (`gemini-4-neon-high`) verifies code + tests + generated JSON against this ledger before Wave A2 commit.
