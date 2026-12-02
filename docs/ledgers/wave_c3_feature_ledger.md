# Wave C3 Exhaustive Feature Ledger: Site Galleries (`/blocks`, `/view/:style/:name`, `/examples/*`, `/charts/:type`, `/typeset`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_c3_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8HX8724RYH7PQW50VABAY` (`Wave C3`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified via 203/203 workspace tests + `wasm32` + `94x8` `xtask build-registry` + `site/` server 9/9 + `site/` web `wasm32` + `c3-auditor` audit with both blocking defects resolved; live browser sweep deferred to Wave E; decisions recorded in `docs/DECISION_LOG.md` `DEC-C3-01..03`)  
**Reference Baselines**:
- `reference/shadcn-ui/apps/v4/app/(app)/{blocks,examples,charts,(typeset)}/` and `app/(view)/view/`
- `xtask/src/{builder.rs,dep_extractor.rs}` & `crates/registry/registry.json`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 18 Curated `registry:block` Modules (`crates/registry/src/blocks/`, `DEC-C3-01`)
All 18 blocks are self-contained single-file Copy-Own Rust modules under `crates/registry/src/blocks/` (`pub mod blocks;` in `crates/registry/src/lib.rs`), registered in `crates/registry/registry.json` (`type: "registry:block"`, `target: "components/blocks/<snake>.rs"` -> **94 items/style x 8 styles** via `xtask build-registry`), using only `crate::ui::*` and `crate::icons::*`:
- **Auth Blocks (10)**:
  - `login_01.rs`..`login_05.rs` (`Login01`..`Login05`): simple card, split cover, muted card + social, split card + illustration, borderless email/magic-link.
  - `signup_01.rs`..`signup_05.rs` (`Signup01`..`Signup05`): matching 5 signup layout variants.
- **App-Shell Blocks (8)**:
  - `sidebar_01.rs`..`sidebar_07.rs` (`Sidebar01`..`Sidebar07`): version switcher, collapsible sections, submenus, floating sidebar, collapsible groups + search, dropdown submenus + promo card, icon-collapsible rail + team switcher + user avatar footer.
  - `dashboard_01.rs` (`Dashboard01`): `SidebarProvider` + `Sidebar` (`Inset`) + header + 4 KPI `Card`s + interactive `AreaChart`/`ChartContainer` with range switcher + interactive `DataTable`.

### 1.2 Isolated Chromeless `/view/:style/:name` & `/blocks` Gallery (`site/`, `DEC-C3-02`, `DEC-C3-03`)
- Extend `site/build.rs` and `site/src/docs_data.rs` to index `../crates/registry/src/blocks/*.rs` (`block_source`, `highlighted_block_source`) and register all gallery static routes in `all_static_routes()`.
- `site/src/pages/view.rs` (`/view/:style/:name` outside all layouts): validates `:style` against the 8 `STYLES` (fallback `nova`), applies `style-{style}` wrapper without mutating user `localStorage`, renders any of the 18 blocks or 74 demos cleanly.
- `site/src/pages/blocks.rs` (`/blocks`, `/blocks/:category`): category tabs (`Featured`, `Dashboard`, `Sidebar`, `Login`, `Signup`), per-block card with `Preview` / `Code` toggle, viewport width switcher (`Desktop 100%`, `Tablet 60%`, `Mobile 30%`), live `<iframe src="/view/{style}/{name}">` preview, `Open in /view/:style/:name` link, `Copy CLI` (`shadcn-dioxus add <name>`), and interactive file-tree + highlighted source viewer.

### 1.3 `/examples/*`, `/charts/:type`, `/typeset` Galleries & Shell Wiring (`site/`, `DEC-C3-02`)
- `site/src/examples/{mod.rs, dashboard.rs, tasks.rs, playground.rs, authentication.rs, rtl.rs}` + `site/src/pages/examples.rs` (`/examples`, `/examples/:slug`): 5 full-page interactive showcases (`Dashboard`, `Tasks` backed by `DataTable`, AI `Playground` with `Select`/`Slider`/`Tabs`/`Textarea`, split `Authentication`, and full `RTL` wrapped in `DirectionProvider { dir: Some(Direction::Rtl) }` + `dir="rtl"` exercising `cn-rtl-flip`).
- `site/src/pages/charts.rs` (`/charts`, `/charts/:chart_type`): 7 category tabs (`area`, `bar`, `line`, `pie`, `radar`, `radial`, `tooltip`) with 3 interactive chart cards per category powered by Wave B6 `chart.rs`.
- `site/src/pages/typeset.rs` (`/typeset`): interactive typography playground (26 body fonts, 27 heading fonts, size/leading/tracking/measure controls, live editorial specimen, apply-to-site & Copy CSS).
- `SiteShellLayout` in `site/src/components/docs_layout.rs` (or `site_shell_layout.rs`), updated `site/src/routes.rs`, `site/src/components/site_header.rs` (7 top nav links: `Docs`, `Components`, `Blocks`, `Charts`, `Examples`, `Colors`, `Create`), and `[dir="rtl"] .cn-rtl-flip { transform: scaleX(-1); }` in `site/assets/input.css`.

### 1.4 Verification & Read-Only Conformance Audit
- Serialized `cargo test --workspace`, `wasm32`, `xtask build-registry --output site/public/r` (`94` items/style × 8 styles), `cargo test --manifest-path site/Cargo.toml --features server`, `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown`.
- Read-only Conformance Audit (`c3-auditor`, `gemini-4-neon-high`).

---

## 2. Empirical Verification Evidence
- `cargo test --workspace`: 203 passed, 0 failed (`12` CLI unit + `5` CLI E2E + `158` registry incl. 5 block mount tests + `16` schema + `12` xtask).
- `cargo check -p shadcn-dioxus-schema -p shadcn-dioxus-registry -p shadcn-dioxus --target wasm32-unknown-unknown`: exit 0.
- `cargo run -p xtask -- build-registry --output site/public/r`: exit 0 (`8 styles, 94 items/style, 7 base colors, 24 themes` — 18 `registry:block` items + 76 existing items).
- `cargo test --manifest-path site/Cargo.toml --features server`: 9 passed, 0 failed (`0` warnings); `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown`: exit 0 (`0` warnings).
- Read-only Conformance Audit (`c3-auditor`, board `#213`): 2 blocking defects (`/blocks/featured` normalization + `/view/:style/:name` `documentElement` style class override & restore on unmount) resolved and re-verified.
