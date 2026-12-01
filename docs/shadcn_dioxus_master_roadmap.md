# `shadcn-dioxus` Macroscopic Master Roadmap & Feature Ledger

**Document Identifier**: `ui/shadcn-dioxus/docs/shadcn_dioxus_master_roadmap.md`  
**Target Workspace**: `ui/shadcn-dioxus` (`https://github.com/techton7/shadcn-dioxus`, built atop `ui/monoxus` headless primitives and `blitz` / Web dual-host)  
**Current Truth State**: `[ledger-pending-approval]` (Macroscopic Master Ledger; individual Waves require dedicated Wave-level Exhaustive Feature Ledgers prior to `.rs` implementation)  
**Reference Baselines (Direct Source Audit)**:
- `shadcn-ui`: `ui/reference/shadcn-ui` (`packages/shadcn/src/*`, `apps/v4/registry/*`, `apps/v4/app/*`, `templates/*`)
- `shadcn-svelte`: `ui/reference/shadcn-svelte` (`packages/cli/src/*`, `docs/src/lib/registry/*`, `docs/scripts/*`, `docs/src/routes/*`)
- Local substrates: `ui/monoxus` (`ui/reference/monoxus_primitive_roadmap.md`), `ui/monoxus-site`, `blitz` (`0.3.0-beta.4`, `stylo 0.24.0`, `usvg 0.50.0`, `anyrender_vello_gpu 0.12.0`)

**Active SSoT Work Graph Anchors (`ah work`, `/shadcn-dioxus` `01M7BTNM5T39Q7SANTPESPRJB6`)**:
- **Master Roadmap Spec**: `01M83Z4FZSDZH7VPFG4NAQS3TP` (`draft`) — Root anchor for incremental Track A–E tree expansion
- **Existing Component Specs (Preserved & Cross-Referenced)**:
  - `01M7BTR87GMCWVGDH8YQZB1FY3` (`todo`) — Toaster / Sonner Styled Component & Theme Layer (`docs/shadcn_toast_styling_capability_ledger.md`)
  - `01M7RQKRFGP51V9MB2Y50J8HSC` (`draft`) — Styled Tier 1 and Tier 2 `shadcn-dioxus` Wrapper Backlog (20 draft tasks tracking downstream `monoxus` wrappers)

---

## 1. Governance Rules, Macroscopic Architecture & Day-1 Seams

### 1.1 Ledger-Gated Tree-Expansion Workflow
Per workspace `AGENTS.md` and `docs/README.md`:
1. This document serves as the **Macroscopic Feature Ledger & Master Roadmap** accounting for the complete upstream surface of `shadcn-ui` and `shadcn-svelte` so no architectural axis, CLI capability, design-system feature, or component dependency is omitted from `ah work`.
2. Each Track (`A`–`E`) and Wave (`A1`–`E`) expands incrementally as child `ah work` `spec`/`task` nodes under `01M83Z4FZSDZH7VPFG4NAQS3TP`.
3. Every Wave MUST author a Wave-scoped Exhaustive Feature Ledger (`ui/shadcn-dioxus/docs/ledgers/<wave>_feature_ledger.md`, `[ledger-pending-approval]`) and receive explicit user approval before `.rs` implementation begins.
4. **Truth-State Progression**: `[ledger-pending-approval]` -> `[contract-implemented]` (unit/integration/CLI/registry build tests) -> `[runtime-proven]` (live Web via `ego-browser` + live Blitz Native via `blitz-host` / `dioxus-gui-test --mode parity`).

### 1.2 Agreed Macroscopic Architecture Decisions
1. **Unified Cargo Workspace (`ui/shadcn-dioxus`)**: Upgrade existing `ui/shadcn-dioxus` from `dioxus = "0.7.0"` to `dioxus = "0.8.0-alpha.3"` + `monoxus` + `blitz >= 0.3.0-beta.4`:
   ```text
   ui/shadcn-dioxus/
   ├── Cargo.toml                 # Workspace root
   ├── crates/
   │   ├── schema/                # Serde schemas: components.json, registry.json, registry-item.json, preset
   │   ├── registry/              # Compilable SSoT styled components, hooks/, lib/, examples/, blocks/, styles/
   │   └── cli/                   # `shadcn-dioxus-cli` package shipping `shadcn-dioxus` binary
   ├── apps/
   │   └── site/                  # Dioxus 0.8 Web SPA + Cloudflare Worker (`monoxus-site` template) + public/r/
   ├── xtask/                     # `syn` dep extractor + `.cn-*` style expander -> public/r/styles/<style>/<item>.json
   ├── docs/                      # Master roadmap + per-Wave ledgers
   └── tests/gui/                 # `dioxus-gui-test --mode parity` cross-host visual baselines
   ```
2. **Distribution Priority (Hybrid)**:
   - **Primary**: Copy-Own CLI (`shadcn-dioxus-cli`) + static JSON registry (`public/r/styles/<style>/<item>.json`). Required for zero-config Tailwind CSS v4 source scanning/tree-shaking inside consumer `src/components/ui/`, direct source customization, and minimal compile time.
   - **Secondary**: Compilable SSoT crate (`crates/registry` / `shadcn-dioxus` with per-component Cargo features) guaranteeing all registry `.rs` sources compile and pass Web + Blitz Native parity tests, powering `apps/site` live previews, and allowing optional crate consumption.
3. **Variants, `cn()`, and Icons**:
   - **Variants**: Pure Rust `enum` + `const fn` class mapping (zero proc-macro lock-in).
   - **`cn()`**: Isolated behind a single `utils::cn()` facade with real Tailwind CSS v4 conflict resolution (never naive string join). Evaluate `tw_merge` (explicitly targeting Tailwind v4) vs `tailwind_fuse` (`0.3.2`, v4 rule coverage unverified) vs lightweight internal merger during Wave A1 before finalizing the implementation behind `utils::cn()`.
   - **Icons**: Zero-external-crate pure RSX Lucide `<svg>` module (`ui/icons.rs`, ~15–25 component chrome icons) for MVP through Track B to avoid Dioxus `0.8.0-alpha.3` crate lock-in and guarantee Blitz Native `usvg` parity; reserve `icon_library` in `components.json` for Wave D2 multi-pack CLI transforms.

### 1.3 Day-1 Structural Seams (Fixed in Track A to Prevent 60-Component Rewrites)
- **Semantic `.cn-*` Authoring + `style-*.css` Expansion**: Author SSoT components once with semantic `.cn-*` marker classes (matching `shadcn-ui` / `shadcn-svelte`); `xtask build-registry` parses `styles/style-{vega,nova,maia,lyra,mira,luma,sera,rhea}.css` and expands `.cn-*` into concrete Tailwind utilities per style in emitted JSON. MVP validates 1–2 styles (`vega`/`nova`), while all 8 styles activate later without rewriting components.
- **Tailwind v4 Token & Dual-Host CSS Contract**: `@theme inline`, `:root`/`.dark` OKLCH tokens, `baseColor`/`theme`/`radius`/`menuColor`/`menuAccent` slots, and `monoxus`-aligned `@custom-variant` definitions audited against Blitz Native CSS gaps (§4.2).
- **v4-Compatible Config & Registry Schema**: Reserve `style`, `iconLibrary`, `rtl`, `menuColor`, `menuAccent`, `registries` (namespaced), `cssVars`, `css`, `fonts`, `dependencies`, `registryDependencies` in `crates/schema` from Day 1.

---

## 2. CLI, Registry Protocol, Transformers, Updaters & MCP Surface

### 2.1 Complete CLI Command Matrix (`shadcn-ui` 15 Commands + `shadcn-svelte` Divergences)

| Command | Aliases / Subcommands | Upstream Scope (`shadcn-ui` / `shadcn-svelte`) | `shadcn-dioxus` Verdict | Target Wave |
|---|---|---|---|---|
| `init` | alias `create` | `-t/--template`, `-p/--preset`, `-y/--yes`, `-d/--defaults`, `-f/--force`, `-c/--cwd`, `-n/--name`, `-s/--silent`, `--css-variables`, `--rtl`, `--reinstall`; Svelte adds `--no-deps-install`, `--skip-preflight`, `--proxy`. Scaffolds `components.json`, CSS tokens, `utils.rs`, `Cargo.toml` deps. | **Core (Adapt)** — drop JS `--base`; adopt `--no-deps-install` (edit `Cargo.toml` without `cargo fetch`) | A3 |
| `add` | `[components...]` | `-y/--yes`, `-o/--overwrite`, `-c/--cwd`, `-a/--all`, `-p/--path`, `-s/--silent`, `--dry-run`, `--diff [path]`, `--view [path]`. Resolves registry tree, transforms, updates files/`mod.rs`/CSS/deps/env. | **Core (Adapt)** — add Rust `mod.rs` export wiring; include `--dry-run`/`--diff`/`--view` by D1 | A3 / D1 |
| `apply` | `[preset]` | `--preset <preset>`, `--only [theme\|font]`, `-y`, `-c`, `-s`. Applies preset theme/font to initialized project. | **Core (Adapt)** | C2 / D1 |
| `build` | `[registry]` (Svelte: `registry build`) | `-o/--output` (`./public/r`), `-c/--cwd`. Compiles `registry.json` (with `include` chunks) + AST dep scanning into `<name>.json` + `registry.json`/`index.json`. | **Core (Adapt)** — Rust `syn` + `Cargo.toml` dep extraction (`xtask` + CLI `build`) | A2 / D1 |
| `registry` | `registry add`, `registry validate` | Adds `@ns` or `@ns=url` to `components.json`; validates local `registry.json` or GitHub `owner/repo`. *(Deprecated `registry:build`, `registry:mcp` excluded.)* | **Core / Ecosystem** | D1 |
| `search` | alias `list` | `[registries...]`, `-q/--query`, `-t/--type`, `-l/--limit`, `-o/--offset`, `--json`. | **Ecosystem** | D1 |
| `view` | `<items...>` | Outputs raw resolved JSON for `@ns/item`, URL, GitHub, or local file. | **Ecosystem** | D1 |
| `info` | — | `--json`, `-c/--cwd`. Reports Dioxus/Tailwind version, paths, aliases, installed components, resolved preset. | **Ecosystem** | D1 |
| `docs` | `<components...>` | `--json`, `-c/--cwd`. Prints component doc/API URLs from registry metadata. | **Ecosystem** | D1 |
| `preset` | `decode`, `resolve` (`info`), `url`, `open` | Encodes/decodes V1/V2 Base62 preset codes and `/create?preset=` URLs. | **Ecosystem** | C2 / D1 |
| `mcp` | `mcp init` | Stdio MCP server (`shadcn-dioxus mcp`) + client config writer (`--client claude\|cursor\|vscode\|codex\|opencode`). | **Ecosystem** | D2 |
| `migrate` | `<migration> [path]` | `-l/--list`, `-f/--from`, `-t/--to`. Runs `icons`, `base-color`, `rtl` migrations. *(`radix` migration excluded.)* | **Ecosystem** | D2 |
| `diff` | `[component]` | Deprecated upstream in favor of `add [component] --diff`. | **Excluded (Legacy)** — implement `add --diff` directly | — |
| `eject` | — | Inlines `@import "shadcn/tailwind.css"` and removes npm `shadcn` dep. | **Excluded (JS/npm-only)** — CSS is owned directly in project | — |
| `update` | *(Svelte hidden legacy)* | Hidden command re-fetching installed items. | **Excluded (Legacy)** | — |

### 2.2 Complete `components.json` Schema (`shadcn-dioxus` Adaptation)
Derived from `shadcn-ui/packages/shadcn/src/registry/schema.ts` (`rawConfigSchema`, `configSchema`, `workspaceConfigSchema`) and `shadcn-svelte/packages/cli/src/utils/config/schema.ts`:
- **Included & Adapted Fields**:
  - `$schema?: String` (default `"https://shadcn-dioxus.com/schema.json"` or repo domain)
  - `style: String` (default `"vega"` or `"nova"`, one of the 8 styles)
  - `tailwind`: `{ css: String (default "assets/input.css"), baseColor: String (default "neutral"), cssVariables: bool (default true), prefix?: String }` *(drop legacy v3 `tailwind.config.js`)*
  - `iconLibrary?: String` (default `"lucide"`; reserves multi-pack slot)
  - `rtl?: bool` (default `false`)
  - `menuColor?: "default" | "inverted" | "default-translucent" | "inverted-translucent"` (default `"default"`)
  - `menuAccent?: "subtle" | "bold"` (default `"subtle"`)
  - `aliases`: `{ components: String ("crate::components"), utils: String ("crate::components::ui::utils"), ui: String ("crate::components::ui"), hooks: String ("crate::hooks"), lib: String ("crate::lib") }` + filesystem root mapping (`src_root`, default `"src"`)
  - `registries?: Map<"@<ns>", String | { url, params?, headers? }>` (built-in `"@shadcn-dioxus"` default URL template `"{registry}/styles/{style}/{name}.json"`)
  - `workspaceConfigSchema` (optional Cargo workspace multi-crate path map)
- **Excluded JS/TS Fields**: `rsc`, `tsx`, `typescript`, `sveltekit`, `tailwind.config`.

### 2.3 Complete Registry Protocol Schema (All 14 `registryItemType` Values)
From `shadcn-ui/src/registry/schema.ts` & `shadcn-svelte/src/utils/registry/schema.ts`:
1. `registry:lib` (`utils.rs`, helpers)
2. `registry:block` (multi-file page/section blocks)
3. `registry:component` (reusable non-UI components)
4. `registry:ui` (core styled UI components)
5. `registry:hook` (Dioxus custom hooks, e.g. `use_mobile`)
6. `registry:page` (route page, `target` required)
7. `registry:file` (arbitrary file, `target` required; transformers skipped)
8. `registry:theme` (CSS var theme payload)
9. `registry:style` (style definition)
10. `registry:item` (universal item; transformers skipped)
11. `registry:base` (preset/init payload adding `config?: DeepPartial<RawConfig>`)
12. `registry:font` (font metadata `{ family, provider, import, variable, weight?, subsets?, selector?, dependency? }`)
13. `registry:example` *(internal docs preview only)*
14. `registry:internal` *(internal only)*

- **`registrySchema`**: `$schema?`, `name`, `homepage`, `include?` (chunked registry files), `items`, `pagination? { total, offset, limit, hasMore }`.
- **`registryItemSchema` common fields**: `$schema?`, `extends?`, `name`, `title?`, `author?`, `description?`, `dependencies?` (Cargo crates), `devDependencies?` (Cargo dev-deps), `registryDependencies?`, `files? [{ path, content?, type, target? }]`, `cssVars? { theme?, light?, dark? }`, `css?` (recursive CSS AST object), `envVars?`, `meta?`, `docs?`, `categories?`.
- **Addressing, Auth & Tree Resolution** (from `src/registry/{address,builder,env,validator,fetcher,resolver}.ts`):
  - Address kinds: `url` (`http(s)://`), `file`, `namespace` (`@ns/item`), `github` (`owner/repo/item[#ref]`), default builtin.
  - `${ENV_VAR}` expansion in `url`/`params`/`headers` (fail closed with missing-env diagnostic; omit headers with empty expansion).
  - Kahn topological sort (`registry:theme` first, dependencies before dependents), deep-merge of `dependencies`/`cssVars`/`css`/`envVars`, file deduplication by resolved target path.

### 2.4 Transformers & Updaters Surface

| Pipeline Stage | Upstream Module(s) | `shadcn-dioxus` Verdict & Rust Adaptation | Wave |
|---|---|---|---|
| **Transformer** | `transformImport` / `transformImports` | **Core** — rewrite `crate::components::ui::*` / `crate::components::ui::utils` paths via `syn` or token-safe path rewriter | A3 |
| **Transformer** | `transformMenu` | **Core** — rewrite `cn-menu-target` (`dark` when `inverted*`, else strip) and `cn-menu-translucent` (inline translucent classes or strip) | A2 / A3 |
| **Transformer** | `transformFont` | **Core** — rewrite `cn-font-heading` -> `font-heading` when `--font-heading` active, else strip | A2 / A3 |
| **Transformer** | `transformCleanup` | **Core** — strip remaining build/authoring `cn-*` marker classes and clean empty class strings | A2 / A3 |
| **Transformer** | `transformIcons` | **Core -> Wave D2** — MVP uses `ui/icons.rs` Lucide RSX; Wave D2 adds multi-library icon replacement | B1 / D2 |
| **Transformer** | `transformRtl` | **Ecosystem** — 38-rule physical->logical class map + `rtl:` variants + `cn-rtl-flip` -> `rtl:rotate-180` + `side` prop rewrite | D2 |
| **Transformer** | `transformTwPrefixes` | **Ecosystem** — prepend Tailwind v4 `tw:` prefix if configured | D1 |
| **Transformer** | `transformCssVars` | **Excluded** — CSS variables are mandatory in `shadcn-dioxus` | — |
| **Transformer** | `transformRsc`, `transformJsx`, `transformStripTypes`, `transformAsChild`/`Render`, `transformNext`, `transformLegacyIcons` | **Excluded (JS/React/TS-only)** | — |
| **Updater** | `updateDependencies` | **Core** — `Cargo.toml` edit (`toml_edit`) / `cargo add` with `--no-deps-install` | A3 |
| **Updater** | `updateFiles` | **Core** — write `.rs` files, skip identical, prompt overwrite unless `-o`, **plus Rust `mod.rs` `pub mod <name>;` registration** | A3 |
| **Updater** | `updateCss` + `updateCssVars` | **Core** — run last; upsert `@custom-variant`, `@theme inline`, `:root`, `.dark`, `@layer base`, `@keyframes`, `@utility`, `@import` | A3 |
| **Updater** | `updateFonts` | **Core (CSS-only path)** — CSS `@import` / `@font-face` / `--font-*` vars (skip `next/font`) | C2 |
| **Updater** | `updateEnvVars` | **Ecosystem** — append missing keys to `.env*` | D1 |
| **Updater** | `updateTailwindConfig` / `Content` | **Excluded (Tailwind v3 JS config only)** | — |

### 2.5 MCP Server Surface (7 Tools — Wave D2)
From `packages/shadcn/src/mcp/index.ts` (stdio transport, `tools` + `logging` capabilities):
1. `get_project_registries` — inspect `components.json` registries
2. `list_items_in_registries` — paginated item listing
3. `search_items_in_registries` — fuzzy/query search across registries
4. `view_items_in_registries` — fetch full `RegistryItem` details
5. `get_item_examples_from_registries` — search and return demo `.rs` source files
6. `get_add_command_for_items` — emit exact `shadcn-dioxus add ...` command
7. `get_audit_checklist` — Dioxus + Tailwind v4 + Blitz Native verification checklist

---

## 3. Design System, 8 Styles, Tailwind v4 Tokens, Presets, Icons & RTL

### 3.1 The 8 Upstream Styles (`style-*.css`)
Verified in `shadcn-ui/apps/v4/registry/styles/style-<name>.css` (416–422 unique `.cn-*` selectors each) and `shadcn-svelte/docs/src/lib/registry/styles/style-<name>.css` (323–329 unique `.cn-*` selectors each):

| Style | Default Pairing (Font / Icons / Base) | Geometry & Radius | Density (`button` / `input`) | Visual Signature |
|---|---|---|---|---|
| `vega` | Inter / Lucide / Neutral | `rounded-md` controls, `rounded-xl` card/dialog | Standard (`h-9`, `--card-spacing: 6`) | Classic look, `border-input`, `shadow-xs`, `ring-3 ring-ring/50` |
| `nova` | Geist / Lucide / Neutral | `rounded-lg` controls, `rounded-xl` card/dialog | Compact (`h-8`, `--card-spacing: 4`) | Flat (`shadow-xs` omitted), `ring-3 ring-ring/50` |
| `maia` | Figtree / Hugeicons / Neutral | Pill/soft (`rounded-4xl` button/input/dialog, `rounded-2xl` card) | Generous (`h-9`, `--card-spacing: 6`) | Soft borderless-feel surfaces (`bg-input/30`), `ring-[3px]` |
| `lyra` | JetBrains Mono / Phosphor / Neutral | Boxy/sharp (`rounded-none` everywhere) | Compact (`h-8`, `--card-spacing: 4`) | Mono-tuned (`text-xs`), sharp `ring-1 ring-ring/50` |
| `mira` | Inter / Hugeicons / Neutral | Subtle rounded (`rounded-md` controls, `rounded-lg` card) | Very dense (`h-7`, `h-6` sm, `px-2`) | Micro typography (`text-xs/relaxed`, `text-[0.625rem]`), `ring-2 ring-ring/30` |
| `luma` | Inter / Lucide / Neutral | Fluid pill (`rounded-4xl` button/card/dialog, `rounded-full` tabs) | Breathable (`h-9`, `--card-spacing: 6`) | Luminous soft elevation (`shadow-md`/`shadow-xl`, `border-transparent bg-input/50`) |
| `sera` | Noto Sans + Playfair Display / Lucide / Taupe | Sharp editorial (`rounded-none` controls/dialog) | Tall/airy (`h-10`, `--card-spacing: 8`, `px-6`) | Editorial (`uppercase tracking-widest`, bottom-border-only inputs) |
| `rhea` | Inter / Lucide / Neutral | Soft rounded (`rounded-2xl` controls, `rounded-[min(var(--radius-4xl),24px)]` card) | Compact Luma (`h-8`, `--card-spacing: 5`) | Soft elevation (`shadow-sm`/`shadow-xl`, `border-transparent bg-input/50`) |

- **Expansion Mechanism (`xtask build-registry` in Wave A2)**:
  - Parse `style-<name>.css` rules (`.cn-<component>[-<part>][-variant-<v>|-size-<s>] { @apply ...; }`) into a `HashMap<String, String>`.
  - Preserve the 5 runtime/CLI allowlisted markers (`cn-menu-target`, `cn-menu-translucent`, `cn-logical-sides`, `cn-rtl-flip`, `cn-font-heading`).
  - Expand all other `.cn-*` tokens inside RSX class strings via whole-token replacement (sorted longest-key-first) + Tailwind merge, stripping non-allowlisted `.cn-*` tokens for distributed `public/r/styles/<style>/<item>.json`.
  - In `apps/site`, import all 8 `style-*.css` under `@layer base` with `@custom-variant style-<name> (&:where(.style-<name> *));` for live style switching (Wave C2).

### 3.2 `tailwind.css` Custom Variants, Animations & Token Inventory
- **9 `@custom-variant` rules** (`packages/shadcn/src/tailwind.css`): `data-open`, `data-closed`, `data-checked`, `data-unchecked`, `data-selected`, `data-disabled`, `data-active`, `data-horizontal`, `data-vertical` — plus `apps/v4/app/globals.css` variants: `dark` (`&:is(.dark *)`), `fixed`, and `style-vega`..`style-rhea`.
  - **Monoxus Adaptation Required (§4.1)**: Add explicit `@custom-variant data-highlighted (&:where([data-highlighted="true"]));` and `@custom-variant data-placeholder (&:where([data-placeholder="true"]));` because `monoxus::select` emits `"true"|"false"` rather than attribute presence.
- **Animations & Utilities**:
  - `@keyframes accordion-down` / `accordion-up` (consumes `--radix-accordion-content-height`, already emitted by `monoxus::accordion`), `animate-caret-blink`, `@utility no-scrollbar`.
  - `tw-animate-css` utilities (`animate-in`, `animate-out`, `fade-in-0`, `fade-out-0`, `zoom-in-90/95`, `zoom-out-90/95`, `slide-in-from-*`, `slide-out-to-*`) — must verify Blitz Native `@keyframes` compatibility (no `@starting-style`, §4.2).
  - Optional v4 utilities: `scroll-fade*` (scroll-driven animations — Web-only progressive enhancement) and `shimmer*` (`@property` + `@keyframes`).
- **OKLCH `:root` / `.dark` & `@theme inline` Tokens**:
  - Core semantic (19): `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `primary`, `primary-foreground`, `secondary`, `secondary-foreground`, `muted`, `muted-foreground`, `accent`, `accent-foreground`, `destructive`, `destructive-foreground`, `border`, `input`, `ring`.
  - Charts (5): `chart-1`..`chart-5`.
  - Sidebar (8): `sidebar`, `sidebar-foreground`, `sidebar-primary`, `sidebar-primary-foreground`, `sidebar-accent`, `sidebar-accent-foreground`, `sidebar-border`, `sidebar-ring`.
  - Docs extras (8): `surface`, `surface-foreground`, `code`, `code-foreground`, `code-highlight`, `code-number`, `selection`, `selection-foreground`.
  - Radii (`--radius: 0.625rem` -> proportional `--radius-{sm,md,lg,xl,2xl,3xl,4xl}`), Fonts (`--font-sans`, `--font-heading`, `--font-mono`), Breakpoints (`--breakpoint-3xl: 1600px`, `--breakpoint-4xl: 2000px`).

### 3.3 Color / Theme / Font / Radius / Menu & Base62 Preset Axes
- **`baseColors`**: 7 primary (`neutral`, `stone`, `zinc`, `mauve`, `olive`, `mist`, `taupe`; plus legacy `gray` in `shadcn-ui` V1/V2 preset table).
- **`themes`**: 24 total — 7 neutral/base themes + 17 accent themes (`amber`, `blue`, `cyan`, `emerald`, `fuchsia`, `green`, `indigo`, `lime`, `orange`, `pink`, `purple`, `red`, `rose`, `sky`, `teal`, `violet`, `yellow`).
- **`fonts`**: 26 body fonts (`17` sans, `2` mono, `7` serif) + 26 heading variants (`font-heading-<name>` + `"inherit"`).
- **`radii`**: 5 values (`default`, `none`, `small` `0.45rem`, `medium` `0.625rem`, `large` `0.875rem`).
- **`menuAccent`**: `subtle` | `bold` (sets `accent = primary`). **`menuColor`**: `default` | `inverted` | `default-translucent` | `inverted-translucent`.
- **Base62 Preset Bit-Packing (V2 `"b"` prefix, 51 bits, Wave C2)**:
  - LSB-to-MSB: `menuColor`(3b) -> `menuAccent`(3b) -> `radius`(4b) -> `font`(6b) -> `iconLibrary`(6b) -> `theme`(6b) -> `baseColor`(6b) -> `style`(6b) -> `chartColor`(6b) -> `fontHeading`(5b). *(V1 `"a"` prefix uses the first 40 bits / 8 fields.)*
- **Icons & RTL (Wave D2)**:
  - 5 upstream `iconLibrary` targets: `lucide`, `tabler`, `hugeicons`, `phosphor`, `remixicon`. MVP ships pure RSX Lucide (`ui/icons.rs`).
  - RTL transform (`shadcn-ui/src/utils/transformers/transform-rtl.ts`): 38 physical->logical Tailwind rules (`ml-`->`ms-`, `left-`->`start-`, `rounded-tl-`->`rounded-ss-`, `border-l`->`border-s`, `text-left`->`text-start`, etc.), additive `rtl:` transforms (`translate-x`, `space-x`, `divide-x`, `cursor-{w,e}-resize`), `cn-rtl-flip` -> `rtl:rotate-180`, and `side="left|right"` -> `"inline-start|inline-end"`.

---

## 4. Local Engine Compatibility Matrix (`monoxus`, `blitz`, `monoxus-site`, `cn`)

### 4.1 `monoxus` Attribute & CSS Custom Property Contract (Source-Verified)
- **Current `ui/monoxus/src/lib.rs`**: 29 exported primitive modules + `foundation` (`alert_dialog`, `accordion`, `aspect_ratio`, `avatar`, `button`, `checkbox`, `collapsible`, `dialog`, `hover_card`, `label`, `meter`, `pagination`, `pin_input`, `popover`, `progress`, `radio_group`, `rating_group`, `scroll_area`, `select`, `separator`, `slider`, `switch`, `tabs`, `toast`, `toggle`, `toggle_group`, `toolbar`, `tooltip`, `visually_hidden`, `accessible_icon`). Remaining 14 primitives are in Batch 2 (`dropdown_menu`, `context_menu`, `menubar`, `navigation_menu`, `calendar`, `range_calendar` — in verification) and Batch 3 (`command`, `combobox`, 6 date/time primitives).
- **Direct Matches**: `data-state` (`open|closed`, `checked|unchecked|indeterminate`, `on|off`, `active|inactive|partial`, `visible|hidden`, `complete|loading|indeterminate`), `data-side`, `data-align`, `data-orientation`, `data-disabled` (`Some("")` vs `None`), Sonner `data-sonner-*` attrs, and `--monoxus-*` + `--radix-*` CSS var aliases (`floating`, `accordion`, `collapsible`, `scroll_area`, `toast`).
- **Critical Mismatches Requiring Explicit Handling in `shadcn-dioxus` Track A**:
  1. `monoxus::select` emits `data-highlighted="true"|"false"` and `data-placeholder="true"|"false"` **always present** (not empty-attr presence). CSS MUST target `[data-highlighted="true"]` / `[data-placeholder="true"]`, NEVER bare `[data-highlighted]` or `[data-placeholder]`.
  2. `data-selected` is `"true"|"false"` on `SelectItem` vs `Some("")|None` on `PaginationPage`.
  3. `data-invalid` is **not emitted** by current `monoxus` primitives; `shadcn-dioxus` MUST style `aria-invalid:*` / `[aria-invalid="true"]` (matching `shadcn-ui` v4).

### 4.2 Blitz Native CSS Capability & Gap Matrix (`blitz 0.3.0-beta.4` / `stylo 0.24.0`, Static Source Audit)

| CSS Feature | Blitz Status | Verified Engine Evidence | `shadcn-dioxus` Design Rule |
|---|---|---|---|
| `oklch()` / `oklab()` | **Supported** | `stylo-0.24.0/color/parsing.rs:232-233`, `blitz-paint/src/color.rs:13-20` -> sRGB | Safe for OKLCH theme tokens (runtime gamut parity verified in Track E) |
| `color-mix()` | **Supported** | `stylo-0.24.0` (`color-mix-multi-color.enabled = true`) | Safe for Tailwind v4 alpha modifiers (`bg-primary/50`) |
| `@layer`, `:is()`, `:where()` | **Supported** | `rule_parser.rs:295`, `selector_parser.rs:596-597` | Safe for Tailwind v4 layers and `@custom-variant dark (&:is(.dark *))` |
| `var()`, `@property` | **Supported** | `custom_properties.rs`, `preferences.toml:56` | Safe for `@theme inline` and `--tw-*` properties |
| `box-shadow` rings, `outline-offset` | **Supported (`blitz >= 0.3.0-beta.4`)** | `box_shadow.rs:11-135`, `border.rs:645-712` (`solid`/`auto` outlines only) | Upgrade `ui/shadcn-dioxus` from `blitz v0.2.7` to `>= 0.3.0-beta.4`; avoid dashed/dotted outlines |
| `@keyframes` / transitions | **Supported w/ caveats** | `traversal.rs:64-420`, animation/transition events | Use `@keyframes` or two-frame `next_frame().await` before state flips; avoid `@starting-style` |
| Inline `<svg>` (`currentColor`, `stroke-width`) | **Supported (`usvg 0.50.0`)** | `svg_attrs.rs:98-106`, `serialize.rs:158-272` | Pure RSX Lucide `<svg>` works; verify `[&_svg:not([class*='size-'])]:size-4` live in Track E |
| `.dark` class switching | **Supported** | `mutator.rs:400-402`, `device.rs:89-92` | Toggle `.dark` on root container / `<html>` |
| **`:has()`** | **GAP (Disabled)** | `selector_parser.rs:601-603` (`has-selector.enabled = false`) | **MUST NOT** rely on `has-[...]:` (`Button` `has-[>svg]:px-3`, `Card` `has-data-[slot=card-action]`, `Field` `has-[:disabled]`) for Native parity; use explicit Rust props/conditional classes |
| **`@container` queries** | **GAP (Unsupported)** | `rule_parser.rs:285` (`gecko`-only), `query_container_size` stubbed | **MUST NOT** rely on `@sm:`/`@md:` container queries in Native-parity components (`card`, `field`, `sidebar`) |
| **`@starting-style`** | **GAP (Disabled)** | `rule_parser.rs:297` (`starting-style-at-rules.enabled = false`) | Replace `starting:` entry transitions with `@keyframes` or `next_frame().await` mounted transitions |
| **`field-sizing: content`** | **GAP (Gecko-only)** | `longhands.toml:4250-4258` (`engine = "gecko"`) | Auto-resizing `Textarea` is Web progressive enhancement only |
| **`backdrop-filter`** | **GAP (Vello no-op)** | `anyrender_vello_gpu/cpu` ignores `_backdrop_filter` (`skia` only) | Overlays/headers using `backdrop-blur-*` MUST remain legible with alpha background alone |

### 4.3 Reusable Local Infrastructure & `cn()` Candidate Status
- **From `ui/monoxus-site`**: Dioxus `0.8.0-alpha.3` + `Dioxus.toml` native Tailwind v4 pipeline (`tailwind_input`/`tailwind_output`), `build.rs` zero-JS markdown+TOC+syntax-highlighter+`llms.txt`+`search-index.json`, `ThemeProvider`, `DocsLayout`, `SearchDialog`, `ComponentPreview`, `wrangler.jsonc` + Cloudflare Worker (`Accept: text/markdown` negotiation + redirects) + GitHub Actions deploy.
- **From `ui/shadcn-dioxus/tests/gui/`**: `dioxus-gui-test --mode parity` contract (`gui.toml`, `Pretendard` font verify, desktop viewport, double-rAF + idle frames settle).
- **Rust Tailwind Merge Crates (Wave A1 verification gate)**:
  - `tw_merge` (`rust-ui/ui`, `0.1.x`): advertises Tailwind CSS v4 conflict resolution (`tw_merge!`, `tw_join!`, `MergeOptions`). **Unverified locally** — audit source & v4 rule coverage in Wave A1.
  - `tailwind_fuse` (`gaucho-labs`, `0.3.2`): mature Rust `tw_merge!`/`tw_join!`. **Unverified locally** whether v4 utilities (`shadow-xs`, `outline-hidden`, `bg-linear-*`, `@theme` tokens) are covered.

---

## 5. Exhaustive 63-Component Catalog, Dependency DAG & Non-UI Assets

### 5.1 Complete 63-Component Matrix (Union: 62 `shadcn-ui/bases/radix/ui` + `range-calendar`)
Verified acyclic DAG (0 cycles, max depth 2). **Critical correction vs initial draft**: `label` and `separator` sit in **Wave B1** (Depth 0) because `button-group`, `field`, and `item` depend on them; `sidebar` sits in **Wave B4** (unblocked immediately after B3 + `hooks/use-mobile`, without waiting for `monoxus` Batch 3).

| Wave | # | Component | Upstream Layer / External Engine | Internal `registryDependencies` | Depth | `monoxus` Mapping / Status |
|---|---:|---|---|---|---|---|
| **B1** (20) | 1 | `button` | Pure HTML + `Slot` | — | 0 | `monoxus::button` (Ready; `01M7RQMBH`) |
| **B1** | 2 | `badge` | Pure HTML + `Slot` | — | 0 | Pure HTML (`AsChildSlot`) |
| **B1** | 3 | `card` | Pure HTML | — | 0 | Pure HTML (no `:has()`/`@container` for Native) |
| **B1** | 4 | `input` | Pure HTML | — | 0 | Pure HTML |
| **B1** | 5 | `textarea` | Pure HTML | — | 0 | Pure HTML (`field-sizing` Web-only) |
| **B1** | 6 | `label` | Radix `Label` | — | 0 | `monoxus::label` (Ready; `01M7RQMBP`) |
| **B1** | 7 | `separator` | Radix `Separator` | — | 0 | `monoxus::separator` (Ready; `01M7RQMBM`) |
| **B1** | 8 | `skeleton` | Pure HTML | — | 0 | Pure HTML |
| **B1** | 9 | `spinner` | Pure HTML + icon | — | 0 | Pure HTML + `ui/icons.rs` |
| **B1** | 10 | `alert` | Pure HTML | — | 0 | Pure HTML |
| **B1** | 11 | `kbd` | Pure HTML | — | 0 | Pure HTML |
| **B1** | 12 | `native-select` | Pure HTML `<select>` | — | 0 | Pure HTML |
| **B1** | 13 | `table` | Pure HTML `<table>` | — | 0 | Pure HTML |
| **B1** | 14 | `empty` | Pure HTML | — | 0 | Pure HTML |
| **B1** | 15 | `breadcrumb` | Pure HTML + `Slot` | — | 0 | Pure HTML (`AsChildSlot`) |
| **B1** | 16 | `button-group` | Pure HTML + `Slot` | `separator` | 1 | Composes `separator` |
| **B1** | 17 | `input-group` | Pure HTML | `button`, `input`, `textarea` | 1 | Composes B1 atoms |
| **B1** | 18 | `field` | Pure HTML | `label`, `separator` | 1 | Composes `label`, `separator` |
| **B1** | 19 | `item` | Pure HTML + `Slot` | `separator` | 1 | Composes `separator` |
| **B1** | 20 | `pagination` | Pure HTML / `bits-ui` | `button` | 1 | `monoxus::pagination` + `button` (Ready; `01M81NBNV`) |
| **B2** (14) | 21 | `aspect-ratio` | Radix `AspectRatio` | — | 0 | `monoxus::aspect_ratio` (Ready; `01M7RQMC9`) |
| **B2** | 22 | `avatar` | Radix `Avatar` | — | 0 | `monoxus::avatar` (Ready; `01M7RQMCB`) |
| **B2** | 23 | `progress` | Radix `Progress` | — | 0 | `monoxus::progress` (Ready; `01M7RQMC4`) |
| **B2** | 24 | `checkbox` | Radix `Checkbox` | — | 0 | `monoxus::checkbox` (Ready; `01M7RQMBY`) |
| **B2** | 25 | `radio-group` | Radix `RadioGroup` | — | 0 | `monoxus::radio_group` (Ready; `01M7RQMC2`) |
| **B2** | 26 | `switch` | Radix `Switch` | — | 0 | `monoxus::switch` (Ready; `01M7RQMC0`) |
| **B2** | 27 | `slider` | Radix `Slider` | — | 0 | `monoxus::slider` (Ready; `01M7VP61`) |
| **B2** | 28 | `toggle` | Radix `Toggle` | — | 0 | `monoxus::toggle` (Ready; `01M7RQMBS`) |
| **B2** | 29 | `toggle-group` | Radix `ToggleGroup` | `toggle` | 1 | `monoxus::toggle_group` (Ready; `01M7RQMBV`) |
| **B2** | 30 | `accordion` | Radix `Accordion` | — | 0 | `monoxus::accordion` (Ready) |
| **B2** | 31 | `collapsible` | Radix `Collapsible` | — | 0 | `monoxus::collapsible` (Ready) |
| **B2** | 32 | `tabs` | Radix `Tabs` | — | 0 | `monoxus::tabs` (Ready) |
| **B2** | 33 | `scroll-area` | Radix `ScrollArea` | — | 0 | `monoxus::scroll_area` (Ready; `01M7VP6H`) |
| **B2** | 34 | `direction` | Radix `Direction` | — | 0 | `monoxus::foundation::shared::DirectionProvider` (Ready) |
| **B3** (9) | 35 | `dialog` | Radix `Dialog` | `button` | 1 | `monoxus::dialog` (Ready) |
| **B3** | 36 | `alert-dialog` | Radix `AlertDialog` | `button` | 1 | `monoxus::alert_dialog` (Ready) |
| **B3** | 37 | `sheet` | Radix `Dialog` alias | `button` | 1 | `monoxus::dialog` (Ready) |
| **B3** | 38 | `popover` | Radix `Popover` | — | 0 | `monoxus::popover` (Ready) |
| **B3** | 39 | `tooltip` | Radix `Tooltip` | — | 0 | `monoxus::tooltip` (Ready) |
| **B3** | 40 | `hover-card` | Radix `HoverCard` | — | 0 | `monoxus::hover_card` (Ready; `01M81NBN0`) |
| **B3** | 41 | `select` | Radix `Select` | — | 0 | `monoxus::select` (Ready; note §4.1 attr contract) |
| **B3** | 42 | `sonner` | `sonner` + `next-themes` | — | 0 | `monoxus::toast` (Ready; `01M7BTR87`) |
| **B3** | 43 | `input-otp` | `input-otp` | — | 0 | `monoxus::pin_input` (Ready; `01M81NBNV`) |
| **B4** (7) | 44 | `sidebar` | Pure HTML + `Slot` | `button`, `separator`, `sheet`, `tooltip`, `input`, `use-mobile`, `skeleton` | 2 | Unblocked after B3 + `hooks/use-mobile` |
| **B4** | 45 | `dropdown-menu` | Radix `DropdownMenu` | — | 0 | `monoxus::dropdown_menu` (Batch 2; `01M839TKW`) |
| **B4** | 46 | `context-menu` | Radix `ContextMenu` | — | 0 | `monoxus::context_menu` (Batch 2; `01M839TKW`) |
| **B4** | 47 | `menubar` | Radix `Menubar` | — | 0 | `monoxus::menubar` (Batch 2; `01M839TKW`) |
| **B4** | 48 | `navigation-menu` | Radix `NavigationMenu` | — | 0 | `monoxus::navigation_menu` (Batch 2; `01M839TKY`) |
| **B4** | 49 | `calendar` | `react-day-picker` | `button` | 1 | `monoxus::calendar` (Batch 2; `01M839TM`) |
| **B4** | 50 | `range-calendar` | `bits-ui` (Svelte-only) | `button` | 1 | `monoxus::range_calendar` (Batch 2; `01M839TM`) |
| **B5** (2+) | 51 | `command` | `cmdk` | `dialog`, `input-group` | 2 | `monoxus::command` (Batch 3 Tier 4B) |
| **B5** | 52 | `combobox` | `@base-ui/react` | `button`, `input-group` | 2 | `monoxus::combobox` (Batch 3 Tier 4B) |
| **B6** (11) | 53 | `carousel` | `embla-carousel-react` | `button` | 1 | Dedicated scout (pure Rust/CSS scroll-snap vs custom engine) |
| **B6** | 54 | `resizable` | `react-resizable-panels` | — | 0 | Dedicated scout (pointer-capture split pane engine) |
| **B6** | 55 | `drawer` | `vaul` | — | 0 | Dedicated scout (gesture snap-point sheet atop `monoxus::dialog`) |
| **B6** | 56 | `chart` | `recharts` / `layerchart` | (`card`) | 0 | Dedicated scout (Rust SVG chart adapter / `dioxus/graphics`) |
| **B6** | 57 | `form` | `v4` stub / Svelte `formsnap` | `button`, `label` | 0/1 | Dedicated scout (Dioxus form validation vs `field` composition) |
| **B6** | 58 | `attachment` | AI/Chat Pure HTML + `Slot` | `button` | 1 | Wave B6 AI/Chat suite |
| **B6** | 59 | `bubble` | AI/Chat Pure HTML + `Slot` | — | 0 | Wave B6 AI/Chat suite |
| **B6** | 60 | `marker` | AI/Chat Pure HTML + `Slot` | — | 0 | Wave B6 AI/Chat suite |
| **B6** | 61 | `message` | AI/Chat Pure HTML | — | 0 | Wave B6 AI/Chat suite |
| **B6** | 62 | `message-scroller` | `@shadcn/react` | `button` | 1 | Wave B6 AI/Chat suite (port stick-to-bottom scroll logic) |
| **B6** | 63 | `questionnaire` | `@shadcn/react` | `button` | 1 | Wave B6 AI/Chat suite (port multi-step questionnaire state) |

- **Bonus `monoxus`-Native Primitives (Outside 63-Union)**: `monoxus` also provides `meter` (`01M7RQMC7`), `toolbar` (`01M81NBN0`), `rating_group` (`01M81NBQ`), and Tier 5C date/time pickers (`date-picker`, `date-range-picker`, `date-field`, `time-field`). These will be offered as first-class `shadcn-dioxus` registry extensions alongside B2/B3/B5.

### 5.2 Non-UI Registry Assets Inventory

| Asset Kind | Upstream Inventory (`shadcn-ui` / `shadcn-svelte`) | `shadcn-dioxus` Plan | Wave |
|---|---|---|---|
| `hooks/` | `use-mobile` (1 hook; Svelte `is-mobile.svelte.ts`) | `hooks/use_mobile.rs` (viewport breakpoint signal via `oxidase`) | B3/B4 (before `sidebar`) |
| `lib/` | `utils.ts` (`cn`); Svelte adds `casing.ts` | `utils.rs` (`cn()` facade) | A1 |
| `blocks/` | `shadcn-ui`: 30 (`login-01..05`, `signup-01..05`, `dashboard-01`, `sidebar-01..16`, `preview*`) + 32 legacy `calendar-01..32`; `shadcn-svelte`: 147 (incl. `otp-01..05`, `calendar-01..32`, `chart-*`) | Curated Rust/Dioxus blocks: `login`, `signup`, `sidebar`, `dashboard`, `otp`, `calendar` | C3 |
| `charts/` | 70 charts across 7 types (`area`, `bar`, `line`, `pie`, `radar`, `radial`, `tooltip`) | Gated on Wave B6 Rust `chart` engine verdict | B6 / C3 |
| `templates/` | 10 JS starters (`next`, `vite`, `react-router`, `astro`, `start` × app/monorepo) | Dioxus starters (`dioxus-web`, `dioxus-fullstack`, `dioxus-native` workspace) | D2 |

---

## 6. Documentation Site (`apps/site`) Feature & Route Matrix

Built on `ui/monoxus-site` infrastructure (Dioxus `0.8.0-alpha.3` + Tailwind v4 + `build.rs` + Cloudflare Worker).

| Route / Capability | Upstream Scope | `shadcn-dioxus` Implementation Strategy | Wave |
|---|---|---|---|
| `/` (Home) | Hero + `CardsDemo` showcase | Hero + live `CardsDemo` (composed from Wave B1–B3 components) | C1 |
| `/docs/*` & `/docs/changelog` | MDX docs, TOC, copy-markdown, prev/next | `build.rs` `pulldown-cmark` + Rust/TOML/CSS/Bash highlighter + TOC + `Accept: text/markdown` worker | C1 |
| `<ComponentPreview>` & Code Viewer | Live demo + code tabs + CLI install tabs + copy | Dogfoods `crates/registry` + `build.rs` demo source embedding + `shadcn-dioxus add` tab | C1 |
| Global Search (`Cmd+K`) | `CommandMenu` | Initial `Dialog` search (`monoxus-site` pattern) -> upgrade to `command` in Wave B5 | C1 -> B5 |
| Dark Mode & User Config | `.dark` toggle + persisted theme/layout prefs | `ThemeProvider` (`localStorage` + `prefers-color-scheme`) | C1 |
| `/r/*` Static Registry JSON | `index.json`, `styles/<style>/<item>.json`, `colors/`, `themes/`, `icons/` | Emitted by `xtask build-registry` into `apps/site/public/r/` with Cloudflare Worker CORS/cache headers | C1 (1–2 styles) / C2 (8 styles) |
| `/llm` & `/llms.txt` | Markdown endpoints + `llms.txt` index | Reuses `monoxus-site` `build.rs` + Worker content negotiation | C1 |
| `/colors` | Tailwind color scales (`hex`/`rgb`/`hsl`/`oklch` copy) | Static color dataset + interactive format switcher | C2 |
| `/create` & `/init` (Preset Studio) | Live 8-style switcher (`@custom-variant style-*`), `baseColor`, `theme`, `font`, `radius`, `menu*`, Base62 preset URL + `GET /init?preset=` | Cloudflare Worker `/init` JSON builder + live CSS var/style-class switcher | C2 |
| `/blocks` & `/view/[style]/[name]` | Block gallery + file tree + isolated responsive iframe | Dedicated `/view/:style/:name` route + block viewer | C3 |
| `/examples/*` | `dashboard`, `tasks`, `playground`, `authentication`, `rtl` | Full-page dogfooding showcases | C3 |
| `/charts/[type]` | 70 charts across 7 categories | Gated on Wave B6 `chart` verdict | C3 |
| `/og`, `/rss.xml`, `/sitemap.xml` | SEO & feeds | Static generation in `build.rs` + Worker | C2/C3 |
| `/typeset` | Experimental typography pairing explorer (`shadcn-ui` only, absent in `shadcn-svelte`) | **Deferred / Out of Scope** | — |

---

## 7. Explicit Upstream Exclusions & Rust/Dioxus Divergences

1. **JS/React/TS-Only Exclusions**: `rsc` (`"use client"`), `tsx`/`typescript` type-stripping, `transformAsChild`/`transformRender` (Radix vs Base UI JSX rewrite), `transformNext` (Next.js middleware), `tailwind.config.js` v3 updater, `eject` (npm `shadcn` CSS package), deprecated `diff`/`registry:build`/`registry:mcp`/`update` commands, `migrate radix`, `base` framework switcher (`radix` vs `base` vs `aria` — `shadcn-dioxus` targets `monoxus` exclusively).
2. **Mandatory CSS Variables**: `tailwind.cssVariables = false` (`transformCssVars` inline palette fallback) is excluded; Tailwind v4 CSS variables are mandatory.
3. **Blitz Native Dual-Host Divergences (§4.2)**: Components targeting Native visual parity MUST avoid `:has()`, `@container`, `@starting-style`, and `field-sizing` as load-bearing layout rules, replacing them with explicit Rust props/classes or `@keyframes` + `next_frame().await` transitions, and MUST remain legible when `backdrop-filter` is a no-op under Vello.
4. **`monoxus` Attribute Alignment (§4.1)**: `data-highlighted` and `data-placeholder` target explicit `"true"` values via `@custom-variant` unless/until `monoxus::select` normalizes to attribute presence; invalid state targets `aria-invalid:*`.

---

## 8. Execution Graph & `ah work` Tree Expansion Plan

```mermaid
flowchart TD
    A1["Wave A1: Workspace, Schema, cn(), Tokens & Blitz CSS Ledger"] --> A2["Wave A2: .cn-* 8-Style Compiler & xtask build-registry"]
    A2 --> A3["Wave A3: shadcn-dioxus-cli Core (init, add, mod.rs, CSS)"]
    A3 --> B1["Wave B1: 20 Pure HTML & Core Atoms (incl. label, separator, pagination)"]
    A3 --> C1["Wave C1: apps/site Docs Shell MVP + /r/* + llms.txt"]
    B1 --> B2["Wave B2: 14 Tier 1-2, Disclosure & Direction Wrappers"]
    B1 --> B3["Wave B3: 9 Overlay, Feedback (Sonner) & Input-OTP Wrappers"]
    B2 --> C1
    B3 --> C1
    B3 --> B4["Wave B4: Sidebar + 6 Batch-2 Wrappers (Menus, Calendars)"]
    B4 --> B5["Wave B5: Command, Combobox & Date Pickers (Batch 3)"]
    B3 --> C2["Wave C2: Live 8-Style Switcher, /colors, /create Preset Studio"]
    A3 --> D1["Wave D1: CLI diff/apply/view/search/info/registry-build/@ns"]
    B4 --> C3["Wave C3: /blocks, /view iframe, /examples"]
    B5 --> B6["Wave B6: Ecosystem-Gated (Carousel, Chart, Drawer, Resizable, Form, AI)"]
    D1 --> D2["Wave D2: MCP Server, RTL Transform, Multi-Icon, Templates"]
    B1 --> E["Track E: Incremental Web <-> Blitz Native Parity Gates"]
    B2 --> E
    B3 --> E
```

### Next Tree Expansion Step (Upon Approval of This Macroscopic Ledger)
1. Expand `01M83Z4FZSDZH7VPFG4NAQS3TP` (`phase-1: track-a-foundation`) by creating child `spec` nodes for **Wave A1**, **Wave A2**, and **Wave A3** in `ah work`.
2. Author the Wave A1 Exhaustive Feature Ledger (including local verification of `tw_merge` vs `tailwind_fuse` Tailwind v4 conflict rules and exact `ui/shadcn-dioxus` workspace migration diff) and request approval before editing `.rs` files.
