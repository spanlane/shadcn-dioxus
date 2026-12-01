# `shadcn-dioxus` Macroscopic Master WBS & Exhaustive Feature Ledger

**Document Identifier**: `ui/shadcn-dioxus/docs/shadcn_dioxus_master_roadmap.md`  
**Target Workspace**: `ui/shadcn-dioxus` (`https://github.com/techton7/shadcn-dioxus`, built atop `monoxus v0.2.3` / `ui-sdk v0.2.3` and Web + Blitz Native dual-host)  
**Truth State**: `[ledger-ratified-macroscopic]` (Macroscopic yet Exhaustive WBS & Feature Ledger; every Wave MUST author a Wave-level Exhaustive Feature Ledger under `ui/shadcn-dioxus/docs/ledgers/<wave>_feature_ledger.md` and obtain approval before `.rs` implementation)  
**Audit Date**: 2026-12-02 (Supersedes 2026-11-23 initial draft)

**Reference Baselines (Direct Source Audit)**:
- **Surface SSoT**: `ui/reference/shadcn-ui` (`apps/v4/registry/bases/radix/ui/*`, `bases/base/ui/toast.tsx`, `apps/v4/registry/styles/style-*.css`, `apps/v4/app/*`, `apps/v4/content/docs/*`, `packages/shadcn/src/*`, `packages/react/src/*`, `templates/*`)
- **Logic & Single-Base Reference**: `ui/reference/shadcn-svelte` (`packages/cli/src/*`, `docs/src/lib/registry/*`, `docs/scripts/*`, `docs/src/routes/*`, `docs/content/*`)
- **Verified Local Substrates**:
  - `monoxus = "0.2.3"` (`ui/monoxus/src/lib.rs`, `namespaces.rs` — 46 public primitive modules, PascalCase compound namespaces, `child` render-prop, `field` `data-invalid`, `toast` `next_frame` mount order)
  - `ui-sdk = "0.2.3"` (`#![no_std]` + `alloc` headless core)
  - `dioxus = "0.8.0-alpha.4"`, `oxidase = "0.4.11"`, `blitz` tag `techton-main-v0.3.13` (`stylo 0.24.0`, `stylo_static_prefs 0.24.0`, `taffy 0.16.0`, `usvg 0.50.0`, `vello 0.12.0`, `anyrender 0.15.0`)
  - `ui/monoxus/site` (Dioxus `0.8.0-alpha.4` fullstack/SSG, Tailwind v4, `build.rs` `pulldown-cmark`, Cloudflare Worker)
  - Sibling `dioxus/form` (`formcore v0.1.0` + `formoxus v0.1.0`, `MIT OR Apache-2.0`, real integration target for `form`)
  - Sibling `dioxus/graphics` (`graphics-core`/`tricore`/`trioxus` are 3D/WGPU runtimes; `graphics-ui*` is `PROPRIETARY`, `publish = false` — NOT a dependency target for `chart`)

**Active SSoT Work Graph Anchors (`ah work`, `/shadcn-dioxus` `01M7BTNM5T39Q7SANTPESPRJB6`)**:
- **Root Master Anchor**: `01M83Z4FZSDZH7VPFG4NAQS3TP` (`01M83Z`) — Phased DAG root owning Waves `A1..A3`, `C1`, `B1..B6`, `M`, `C2..C3`, `D1..D2`, `E`
- **Preserved Wave B3 Deliverable**: `01M7BTR87GMCWVGDH8YQZB1FY3` (`01M7BTR87`, `todo`) + task `01M7BTR8FNX62N461B3Q6837YJ` — Toaster / Sonner Styled Component & Theme Layer (`docs/shadcn_toast_styling_capability_ledger.md`)
- **Superseded Legacy Backlog**: `01M7RQKRFGP51V9MB2Y50J8HSC` (`01M7RQKR` + 22 unlinked pre-v0.2.3 `draft` tasks) — Cancelled and superseded by Waves `B1..B6` + `M` under `01M83Z`

---

## 1. Locked Architectural Decisions & Day-1 Seams

### 1.1 Locked Decisions (D1–D5)

| ID | Decision | Locked Choice | Reference Basis / Rationale |
|---|---|---|---|
| **D1** | `utils::cn()` Tailwind v4 Merger | `tw_merge = "0.1"` (default features only, `nom 7`, no proc-macro `variant` feature) behind a thin `utils::cn()` facade | `tailwind_fuse 0.3.2` lacks Tailwind v4 rules (`outline-hidden`, `bg-linear-*`, trailing `!`). `tw_merge 0.1.22` covers v4 collision groups and safely preserves unparsed tokens (`has-[...]`, `w-(--var)`). Facade allows zero-churn backend swap if needed. |
| **D2** | Component Icon Strategy | Zero-dep pure RSX `ui/icons.rs` (~16–22 Lucide chrome glyphs) for `crates/registry` and Copy-Own CLI items; optional `dioxus-icons` restricted to `site/` showcase/blocks | `catalog-scout`: only 16 distinct Lucide glyphs are used across all 23 icon-bearing components. `dioxus-icons 0.2.0-alpha.4` exact-pins `=0.8.0-alpha.4`, generates 1,705 files (25 MB), injects `width="24"`, and supports Lucide only. Pure RSX keeps Copy-Own zero-lock-in and enables Wave D2 multi-pack `transformIcons`. |
| **D3** | Execution Order (Vertical Spine + Bottom-Up WBS) | Phase 1: `A1` -> `A2` -> `{C1 (site/ MVP shell), A3 (CLI MVP)}`; Phase 2: strict bottom-up `B1 -> {B2, B3, M, B5, B6} -> B4` co-delivering styled components + `/docs/components/<name>` + parity verification | Prevents building 60+ components blind to real CSS/Tailwind v4/Blitz rendering while keeping CLI unblocked immediately after `A2` produces `site/public/r/*.json`. |
| **D4** | Repo Layout & Site Slug Hierarchy | Root Cargo workspace (`crates/{schema,registry,cli}`, `xtask`) + **independent `site/` Cargo workspace** (`exclude = ["site"]`, matching `monoxus/Cargo.toml:5`). Preserve `shadcn-ui` top-level routes while using **flat `/docs/components/<name>`** (single `monoxus` base, matching `shadcn-svelte`) | Isolates `dioxus/fullstack`/`tokio`/`pulldown-cmark` from publishable library/CLI crates and avoids `/radix/`/`/base/`/`/aria/` slug noise for a single headless base. |
| **D5** | Governance & `ah work` Granularity | Macroscopic yet Exhaustive Wave-level `spec` tree under `01M83Z` (16 Wave specs across 5 phases); preserve `01M7BTR87` (Sonner); cancel legacy flat backlog `01M7RQKR` (23 draft nodes). Expand component-level `task` nodes only upon per-Wave Exhaustive Feature Ledger approval | Keeps `ah work` 100% exhaustive at Wave scope while avoiding stale drift across 70+ premature atomic tasks. |

### 1.2 Target Repository Layout

```text
ui/shadcn-dioxus/
├── Cargo.toml                 # Workspace root (members = [".", "crates/*", "xtask"], exclude = ["site"])
├── crates/
│   ├── schema/                # Pure, zero-I/O, WASM-safe serde/schemars types (components.json, registry*, preset, address)
│   ├── registry/              # Compilable SSoT styled components, hooks/, lib/utils.rs, ui/icons.rs, styles/style-*.css
│   └── cli/                   # `shadcn-dioxus-cli` package shipping `shadcn-dioxus` binary + stdio MCP server
├── xtask/                     # `syn` + `cargo_metadata` dep extractor + 8-style `.cn-*` expander -> site/public/r/
├── site/                      # Independent `[workspace]` Dioxus 0.8 fullstack/SSG docs + Preset Studio + Worker + public/r/
├── docs/                      # Master WBS Ledger + per-Wave Exhaustive Feature Ledgers (docs/ledgers/)
└── tests/gui/                 # `dioxus-gui-test --mode parity` cross-host Web <-> Blitz Native visual baselines
```

### 1.3 Day-1 Structural Seams (Fixed in Track A)
1. **Distribution Priority (Hybrid)**: Primary Copy-Own CLI (`shadcn-dioxus add`) + static JSON registry (`site/public/r/styles/<style>/<item>.json`); secondary compilable SSoT crate (`crates/registry` / `shadcn-dioxus` with per-component Cargo features) guaranteeing compile checks, unit/integration tests, `site/` live previews, and dual-host parity.
2. **Semantic `.cn-*` Authoring + 8-Style Build Expansion**: Author SSoT components once using `.cn-*` markers; `xtask build-registry` parses `styles/style-{vega,nova,maia,lyra,mira,luma,sera,rhea}.css` (416–422 selectors each) and expands `.cn-*` into concrete Tailwind utilities per style while preserving the 5 CLI/runtime allowlisted markers (`cn-menu-target`, `cn-menu-translucent`, `cn-rtl-flip`, `cn-font-heading`, `cn-logical-sides`).
3. **Uniform `child` Render-Prop Composition**: `monoxus v0.2.3` has zero public `as_child: bool` props; all polymorphic delegation uses `child: Option<Callback<Vec<Attribute>, Element>>` (and `FloatingContentChildProps` for the 9 floating `*Content` primitives). Pure-HTML polymorphic components (`badge`, `breadcrumb`, `button-group`, `item`, `attachment`, `bubble`, `marker`, `sidebar`) adopt the exact same `child` contract + `monoxus::foundation::compose::merge_props`. Always run `utils::cn()` *before* passing resolved `class` strings into `monoxus` because `merge_props` performs naive space concatenation.
4. **Pure Rust Variants**: Replace JS `cva` / `tailwind-variants` with pure Rust `enum` + `const fn` / helper class mapping (zero proc-macro lock-in).

---

## 2. Exhaustive 73-Component Catalog, Dependency DAG & Porting Strategy

**Sources Verified**: `shadcn-ui/apps/v4/registry/bases/radix/ui/*.tsx` (61 TSX; `_registry.ts:424-426` has empty `form` stub), `bases/base/ui/toast.tsx` (1), `apps/v4/content/docs/components/radix/{data-table,date-picker,typography}.mdx` (3), `shadcn-svelte/docs/src/lib/registry/ui/range-calendar` (1), `monoxus v0.2.3` extras (7), plus `hooks/use-mobile` (1).  
**DAG Verification**: Strictly acyclic across all 63 upstream registry nodes (Depth 0: 45, Depth 1: 15, Depth 2: 3 — `combobox`, `command`, `sidebar`).

### 2.1 Bottom-Up Wave Breakdown (73 Components + `use-mobile` Hook)

| Wave | Count | Components (`Depth`, Internal `registryDependencies`) | `monoxus v0.2.3` Mapping / Engine Strategy | Key Internal Logic & Dual-Host Notes |
|---|---:|---|---|---|
| **B1** | 22 + hook | **Pure HTML D0 (16)**: `alert`, `badge`, `breadcrumb`, `bubble`, `card`, `empty`, `input`, `kbd`, `marker`, `message`, `native-select`, `skeleton`, `spinner`, `table`, `textarea`, `typography` (docs recipe). **Atomic `monoxus` D0 (6 + hook)**: `button`, `label`, `separator`, `aspect-ratio`, `direction` (`DirectionProvider`), `toggle`, + `hooks/use_mobile` | 16 Pure HTML + 6 `monoxus` Ready + `oxidase` viewport breakpoint listener | Polymorphic `child` on `badge`, `breadcrumb`, `bubble`, `button`, `marker`. Blitz `:has()` replacements required on `button`, `card`, `alert`, `badge`, `table`, `native-select`, `toggle`, `bubble`, `message`. `card` drops `@container` for Native parity. `textarea` retains explicit `min-h-*`/`rows` (`field-sizing` unsupported). `input`/`textarea`/`native-select` wire `monoxus::field::use_field_control()`. |
| **B2** | 16 | **`monoxus` D0 Form/Disclosure (10)**: `checkbox`, `radio-group`, `switch`, `slider`, `progress`, `avatar`, `input-otp` (`PinInput`), `accordion`, `collapsible`, `tabs`. **D1 Composites (6)**: `toggle-group` (`toggle`), `field` (`label`, `separator`), `input-group` (`button`, `input`, `textarea`), `button-group` (`separator`), `item` (`separator`), `attachment` (`button`) | 10 `monoxus` Ready + `monoxus::Field` + 5 Pure HTML D1 composites | `input-group`: `InputGroupAddon` click skips nested `<button>` and focuses sibling `<input>`. `field`: `FieldError` deduplicates messages; drops `@container/field-group` and `:has()` for Native parity. `monoxus::field` `data-invalid` emits presence (`""`), not `"true"`. |
| **B3** | 14 | **`monoxus` D0 Overlays/Menus/Toast (10)**: `popover`, `tooltip`, `hover-card`, `select`, `dropdown-menu`, `context-menu`, `menubar`, `navigation-menu`, `scroll-area`, `sonner` (`monoxus::Toast`, links `01M7BTR87`). **`monoxus` D1 Modals/Toast (4)**: `dialog` (`button`), `alert-dialog` (`button`), `sheet` (`button`, `monoxus::Dialog`), `toast` [Base UI] (`button`, `monoxus::Toast`) | All 14 `monoxus` Ready | Use `FloatingContentChildProps` on floating `*Content` wrappers. `select` emits `"true"|"false"` for `data-highlighted`/`data-placeholder`/`data-selected` (handled via `@custom-variant`). `sonner` (`01M7BTR87`) verifies live Web + Blitz Native entrance transitions (`toast/components/root.rs:615-636` already applies `next_frame().await`). `navigation-menu` replaces `data-starting-style`/`data-ending-style` with `@keyframes` / `data-state`. |
| **B4** | 7 | **D1 (3)**: `calendar` (`button`), `range-calendar` (`button`), `pagination` (`button`). **D2 (4)**: `combobox` (`button`, `input-group`), `command` (`dialog`, `input-group`), `sidebar` (`button`, `input`, `separator`, `sheet`, `skeleton`, `tooltip`, `use-mobile`), `date-picker` (`popover`, `calendar`, `button` / `monoxus::DatePicker` + `DateRangePicker`) | 6 `monoxus` Ready + `sidebar` Pure HTML/Context composite | `sidebar` (708 LOC upstream): `use_mobile` responsive Sheet switch, `sidebar_state` cookie/storage persistence, `Cmd/Ctrl+B` global keydown listener, deterministic skeleton widths (avoid `Math.random()` SSR hydration mismatch). `combobox` adds styled `ComboboxChips`/`ComboboxChip` sub-parts atop `monoxus::Combobox` multi-select. Track `monoxus` `01M8KSFY` for deterministic SSG `local_today`. |
| **M** | 7 | **Monoxus-Native Extensions (D0)**: `meter`, `toolbar`, `rating-group`, `date-field`, `date-range-field`, `time-field`, `time-range-field` | All 7 `monoxus v0.2.3` Ready | First-class `shadcn-dioxus` styled registry extensions leveraging existing `monoxus` primitives beyond `shadcn-ui` baseline. |
| **B5** | 5 | **Monoxus Promotion Candidates**: **D0 (2)**: `drawer`, `resizable`. **D1 (3, dep `button`)**: `carousel`, `message-scroller`, `questionnaire` | Author pure-Rust headless core in `ui-sdk` + Dioxus runtime in `monoxus` first, then style in `shadcn-dioxus` | Upstream links: `ui-sdk` `01M8DZ9TTM` (`resizable`, `drawer`) and `monoxus` `01M7RQMTC` (`Resizable`). `carousel` needs scroll-snap/keyboard/loop engine; `message-scroller` needs stick-to-bottom + tail spacer + prepend anchor restore; `questionnaire` needs roving focus + shortcut/step state machine. |
| **B6** | 2 + recipe | **External Domain Engines**: `chart` (D0), `data-table` (D1, docs recipe), plus `form` integration guide (`/docs/forms`) | `chart`: dedicated MIT/Apache-2.0 pure-Rust SVG chart adapter (NOT `dioxus/graphics`). `data-table`: headless Rust table engine + styled `table`/`checkbox`/`dropdown-menu`/`input`/`button` recipe. `form`: `dioxus/form` (`formoxus::FieldHandle`) -> `monoxus::field::FieldRoot` | `ChartStyle` scopes `--color-<key>` per chart container; verify Blitz `usvg` compatibility. Confirm `formoxus v0.1.0` crates.io publish state before CLI template bundling. |

---

## 3. Design System, 8-Style `.cn-*` Contract, `monoxus` Attrs & `blitz v0.3.13` CSS Matrix

### 3.1 8 Styles, Tailwind v4 Tokens, Presets & RTL
- **8 Styles (`style-*.css`)**: `vega`, `nova`, `maia`, `lyra`, `mira`, `luma`, `sera`, `rhea` (416–422 `.cn-*` selectors each in `shadcn-ui`; synced in `xtask build-registry` via CSS rule extraction + longest-key-first token expansion + `tw_merge`, stripping non-allowlisted `.cn-*` tokens).
- **Allowlisted Runtime/CLI Markers (5)**: `cn-menu-target`, `cn-menu-translucent`, `cn-rtl-flip`, `cn-font-heading`, `cn-logical-sides`.
- **Tokens & Axes**: 19 core semantic OKLCH tokens + 5 chart + 8 sidebar + 8 docs surface/code tokens + radii (`--radius-{sm..4xl}`) + fonts (`--font-{sans,heading,mono}`) + 7 `baseColors` + 24 `themes` + 26 body/heading `fonts` + 5 `radii` + `menuColor`/`menuAccent` + V1 (40-bit `"a"`) / V2 (51-bit `"b"`) Base62 preset bit-packing + 38-rule RTL transform (`transform-rtl.ts`).
- **Animations**: `@keyframes accordion-down/up` (`--radix-accordion-content-height`), `animate-caret-blink`, `tw-animate-css` (`animate-in`/`animate-out`, `fade-*`, `zoom-*`, `slide-in-from-*`), `@utility no-scrollbar`. (`scroll-fade` / `animation-timeline: scroll()` is Web-only progressive enhancement.)

### 3.2 `monoxus v0.2.3` Attribute & CSS-Var Contract (Source-Verified)

| Contract | `monoxus v0.2.3` Actual Emission | Required `shadcn-dioxus` CSS / Wrapper Rule |
|---|---|---|
| `data-highlighted` | `SelectItem`: ALWAYS `"true"\|"false"`; `Menu`/`Combobox`/`Menubar`/`RangeCalendar`: `Some("")\|None` | Define `@custom-variant data-highlighted (&:where([data-highlighted]:not([data-highlighted="false"])));` (never bare `[data-highlighted]`) |
| `data-placeholder` | `SelectTrigger`: ALWAYS `"true"\|"false"`; `DateField`: `Some("")\|None` | Define `@custom-variant data-placeholder (&:where([data-placeholder]:not([data-placeholder="false"])));` |
| `data-selected` | `SelectItem`: `"true"\|"false"`; `Command`/`Combobox`/`Calendar`/`RangeCalendar`/`Pagination`: `Some("")\|None` | Expand upstream `@custom-variant data-selected` to `&:where([data-selected]:not([data-selected="false"]))` |
| `data-invalid` / `data-disabled` | `Some("")\|None` presence across `field` + 16+ primitives (`aria-invalid="true"` also emitted) | Target `data-invalid:` (`[data-invalid]`), `aria-invalid:`, `data-disabled:`, and `group-data-disabled:` (rewrite upstream `data-[invalid=true]` / `group-data-[disabled=true]`) |
| `data-state`, `data-side`, `data-align`, `data-orientation`, `data-sonner-*` | Aligned across 26 modules | Direct match (`data-side` uses physical `left`/`right`) |
| `--radix-*` / `--monoxus-*` CSS vars | Dual `--monoxus-*` + `--radix-*` emitted for `accordion`, `collapsible`, `select`, `menu*`, `popover`, `tooltip`, `hover-card`, `navigation-menu`, `scroll-area`; `combobox` emits `--monoxus-combobox-*` | Aligned for named Radix vars; do NOT reference `--radix-popper-*` (not emitted) |

### 3.3 `blitz` (`techton-main-v0.3.13`) Dual-Host CSS Capability Matrix (Cross-Verified)

| CSS Feature | Blitz v0.3.13 Status | Verified Engine Evidence | Dual-Host Authoring Rule |
|---|---|---|---|
| `oklch()`, `color-mix()`, `var()`, `@property`, `@layer`, `:is()`/`:where()` | **Supported** | `stylo 0.24.0`, `blitz-paint/src/color.rs:13-20` | Safe for all OKLCH theme tokens and Tailwind v4 alpha modifiers |
| `box-shadow`, `outline-offset`, `@keyframes`/transitions, `.dark` switching | **Supported** | `blitz-paint/src/render/{box_shadow,border}.rs`, `blitz-dom/src/stylo/traversal.rs`, `mutator.rs:733-741` | Safe for shadows, rings, focus outlines, and standard `@keyframes` (no `animation-timeline: scroll()`) |
| Inline `<svg>` (`usvg 0.50.0`) | **Supported w/ caveats** | `blitz-dom/src/node/{svg,serialize}.rs` | Always set explicit `viewBox` + presentation attrs (`fill`/`stroke`/`stroke-width`); size `<svg>` directly; avoid descendant CSS selectors targeting inner `<path>` |
| **`:has()`** | **DISABLED** | `stylo_static_prefs-0.24.0/preferences.toml:40` (`"layout.css.has-selector.enabled" = false`); NOT enabled in `blitz-dom/src/stylo/prefs.rs:1-48` | **MUST NOT** rely on `has-[...]:` / `group-has-...` for load-bearing layout across the 25 affected components (`button`, `card`, `field`, `input-group`, etc.); replace with explicit Rust props/conditional classes |
| **`@container`** | **Unsupported (no-op)** | `blitz-dom/src/stylo/dom.rs:720-726` (`query_container_size` stubbed) | **MUST NOT** rely on `@container` / `@sm:` / `@md:` (`card`, `field`) for Native layout |
| **`@starting-style`** | **Unsupported** | CSSOM parse only (`cssom.rs:132,182`); no cascade/transition entry hook | Replace `starting:` / `data-starting-style` with `@keyframes` or `data-state` transitions |
| **`field-sizing`** | **Unsupported** | Zero references across `blitz-dom`/`blitz-paint`/`stylo_taffy` | Keep explicit `min-h-*`/`rows` fallback on `Textarea` |
| **`backdrop-filter`** | **Vello no-op** (`skia` only) | `anyrender_vello/src/scene.rs:77`, `anyrender_vello_cpu/src/scene.rs:110`, `anyrender_vello_hybrid/src/scene.rs:229` ignore `_backdrop_filter` | Overlays/translucent menus MUST remain legible via alpha background alone |

---

## 4. CLI, Registry Protocol, Transformers, Updaters & MCP Surface

- **Crate DAG**: `crates/schema` (zero-I/O, WASM-safe: `ComponentsJson`, `Registry`, `RegistryItem`, all 14 `RegistryItemType` variants, `@ns`/URL/GitHub/file/`${ENV_VAR}` address parser, Kahn topo-sort, JSON schema emission) -> `xtask` (`syn` + `cargo_metadata` dep extractor + 8-style `.cn-*` expander -> `site/public/r/`) & `crates/cli` (`clap`, `reqwest` w/ proxy, `toml_edit`, `syn`, `similar`, `rmcp`/stdio JSON-RPC).
- **CLI Commands**:
  - **Core MVP (Wave A3)**: `init` (alias `create`, incl. `--no-deps-install`, `--skip-preflight`, `--proxy`, `--css`, alias flags, `--preset`, `--rtl`), `add` (incl. `--dry-run`, `--diff`, `--view`, `--no-deps-install`, `--overwrite`), `diff`, `build` / `registry build`, `info`, `view`, `search` (alias `list`).
  - **Ecosystem (Waves D1–D2)**: `apply`, `preset` (`decode`/`resolve`/`url`/`open`), `registry` (`add`/`validate`), `docs`, `update`, `migrate` (`icons`, `base-color`, `rtl`), `mcp` (`mcp`, `mcp init`).
  - **Excluded JS-only**: `eject`, `rsc`/`tsx`/`typescript`/`sveltekit`/`tailwind.config.js` fields & transformers, `migrate radix`.
- **Rust Updaters & Transformers**:
  - `transformImport` (`crate::components::ui::*` rewrite), `transformMenu` (`cn-menu-target`/`cn-menu-translucent`), `transformFont` (`cn-font-heading`), `transformCleanup`, plus Wave D2 `transformRtl` (38-rule map + `cn-rtl-flip`) and `transformIcons` (5 icon packs).
  - `updateFiles` (safe target check + **Rust `mod.rs` `pub mod <name>;` registration**), `updateDependencies` (`toml_edit` on `Cargo.toml` honoring `--no-deps-install`), `updateCss` + `updateCssVars`, `updateFonts` (CSS `@import`/`@font-face`/`--font-*`), `updateEnvVars`.
- **MCP Server (Wave D2, 7 Tools over stdio)**: `get_project_registries`, `list_items_in_registries`, `search_items_in_registries`, `view_items_in_registries`, `get_item_examples_from_registries`, `get_add_command_for_items`, `get_audit_checklist` (Dioxus/Cargo/Tailwind/Blitz checklist).

---

## 5. Documentation Site (`site/`) Canonical Route & Slug Hierarchy

Forks `ui/monoxus/site` (`Dioxus 0.8.0-alpha.4` fullstack/SSG, `Dioxus.toml` Tailwind v4, `build.rs` `pulldown-cmark` + syntax highlighter + `llms.txt` + `search-index.json` + `sitemap.xml`, `ThemeProvider`, `DocsLayout`, `SearchDialog`, Cloudflare Worker `Accept: text/markdown` negotiation + redirects).

- **Wave C1 (MVP Docs Shell & `/r/*` Serving)**:
  - Routes: `/`, `/docs` (-> `/docs/installation`), `/docs/:..slug`, `/docs/changelog`, `/docs/installation/{web,fullstack,native,manual}`, `/docs/dark-mode/{web,native}`, `/docs/components` + **flat `/docs/components/<name>`**, `/docs/{components-json,theming,cli,monorepo,skills,directory,mcp,registry/*}`, `/r/*` (with CORS `Access-Control-Allow-Origin: *`), `/llms.txt`, `/docs/:..slug.md`, `/search-index.json`, `/sitemap.xml`, `/robots.txt`.
  - New capabilities over `monoxus/site`: markdown-embedded `<ComponentPreview>` / `<ComponentSource>` / `<Callout>` / `<Steps>` AST in `build.rs`; multi-tab `<ComponentPreview>` (Preview / Code / CLI `shadcn-dioxus add` / Manual).
- **Wave C2 (Preset Studio & 8 Styles)**:
  - Live 8-style switcher (`@custom-variant style-*`), `/colors` (26 palettes x 11 shades, OKLCH/HEX/RGB/HSL copy), `/create` interactive customizer, `/preview/:name` chromeless preview route, and Cloudflare Worker `/init?preset=` (+ `/init.md`) JSON builder.
- **Wave C3 (Galleries & Full Showcases)**:
  - `/view/:style/:name` isolated iframe route, `/blocks` & `/blocks/:category` (`login`, `signup`, `sidebar`, `dashboard`, `authentication`), `/examples/{dashboard,tasks,playground,authentication,rtl}`, `/charts/:type` (`area|bar|line|pie|radar|radial|tooltip`), optional `/typeset`.

---

## 6. Bottom-Up Execution Graph & Verification Gates

```mermaid
flowchart TD
    A1["Phase 1 / Wave A1: Workspace, Schema, cn(), Tokens & Blitz CSS"] --> A2["Phase 1 / Wave A2: 8-Style .cn-* Compiler & xtask build-registry"]
    A2 --> C1["Phase 1 / Wave C1: site/ MVP Shell, Flat /docs/components/* & /r/* CORS"]
    A2 --> A3["Phase 1 / Wave A3: shadcn-dioxus-cli Core MVP"]
    A2 --> B1["Phase 2 / Wave B1: Core Atoms & Primitives (22 + use-mobile)"]
    C1 --> B1
    B1 --> B2["Phase 2 / Wave B2: Form Controls & D1 Composites (16)"]
    B1 --> B3["Phase 2 / Wave B3: Overlays, Menus & Sonner (14, links 01M7BTR87)"]
    B1 --> M["Phase 2 / Wave M: Monoxus-Native Extensions (7)"]
    B1 --> B5["Phase 2 / Wave B5: Monoxus Promotion Candidates (5)"]
    B1 --> B6["Phase 2 / Wave B6: External Domain Engines (chart, data-table, formoxus)"]
    B2 --> B4["Phase 2 / Wave B4: Rich Compound & D2 App-Shell (7)"]
    B3 --> B4
    B2 --> B6
    B3 --> C2["Phase 3 / Wave C2: 8-Style Switcher, /colors, /create & /init"]
    C1 --> C2
    B4 --> C3["Phase 3 / Wave C3: /blocks, /view, /examples, /charts"]
    C2 --> C3
    A3 --> D1["Phase 4 / Wave D1: CLI Ecosystem (apply, preset, registry, docs, update)"]
    C2 --> D1
    D1 --> D2["Phase 4 / Wave D2: MCP Server (7 tools), RTL, Multi-Icon & Templates"]
    B4 --> E["Phase 5 / Wave E: Cross-Host Web <-> Blitz Native Parity Gates"]
```

### Mandatory Failure-Mode Verification Assertions (Cross-Cutting)
1. **Tailwind v4 `cn()` Collision Proof (A1)**: Unit tests prove `tw_merge` resolves v4 utility conflicts (`shadow-xs`/`shadow-md`, `outline-hidden`/`outline`, `bg-linear-to-r`/`bg-linear-to-b`, `rounded-4xl`/`rounded-md`, trailing `!`) and preserves unparsed tokens (`w-(--sidebar-width)`, `has-[...]:`) without panics or token loss.
2. **`.cn-*` Style Expansion Proof (A2)**: Snapshot + AST check proves all 8 styles produce valid Tailwind output with zero leaked non-allowlisted `cn-*` tokens and preserve all 5 allowlisted CLI markers.
3. **`monoxus` Attr & Composition Proof (B1–B4)**: Live DOM tests prove `SelectItem`/`SelectTrigger` (`data-highlighted="false"` / `data-placeholder="false"`) do NOT trigger highlighted/placeholder styles, `CommandItem`/`Calendar` presence `data-selected=""` DOES trigger selected styles, `Field` `data-invalid=""` + `aria-invalid="true"` styles match, and `merge_props` never drops consumer Tailwind overrides.
4. **Blitz Native CSS Gap Proof (B1–B4, E)**: Dual-host parity checks (`ego-browser` + `blitz-host` / `dioxus-gui-test --mode parity`) confirm zero layout collapse on the 25 `:has()`-affected components, `card`/`field` without `@container`, `toast`/`sonner` entrance interpolation without `@starting-style`, and translucent menu legibility when Vello `backdrop-filter` is a no-op.
5. **CLI Idempotency & Rust Wiring Proof (A3, D1–D2)**: Integration tests prove `init` + `add --dry-run`/`--diff`/`--no-deps-install` cleanly updates `Cargo.toml` via `toml_edit`, registers `pub mod <name>;` in `mod.rs` without duplicates, and passes `cargo check` on both `wasm32-unknown-unknown` and native targets.

### Upstream Cross-Repo Dependencies to Track
- `ui-sdk` `01M8DZ9TTM` (`draft`) & `monoxus` `01M7RQMTC` (`draft`): headless `resizable` and `drawer` primitives (prerequisite for Wave B5).
- `monoxus` `01M8KSFY` (`draft`): deterministic `Calendar`/`Date` `local_today` for unpinned SSR/SSG routes (affects `site/` SSG calendar/date-picker previews in Wave B4).
- `monoxus` `01M7RQMTA` (`draft`, multi-toaster/`toasterId`/`getHistory`) and `01M7RQMT8`/`01M7RQMT5`/`01M7RQMT3` (`draft`, optional static/overlay variants): non-blocking post-MVP enhancements.
