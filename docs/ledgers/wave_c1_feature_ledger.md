# Wave C1 Exhaustive Feature Ledger: MVP Docs Site Shell (`ui/shadcn-dioxus/site/`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_c1_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4M53ME4GQ7N73RC5D4S` (`Wave C1`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified 2026-12-02: `node --test site/worker/*.test.ts` 16/16 passed, `cargo test --manifest-path site/Cargo.toml --features server` 6/6 passed, `wasm32-unknown-unknown` web check exit 0, `xtask build-registry --output site/public/r` exit 0, conformance audit defects fixed & re-verified; decisions in `docs/DECISION_LOG.md` `DEC-C1-01..04`)  
**Reference Baselines**:
- `ui/monoxus/site/` (`Cargo.toml`, `Dioxus.toml`, `index.html`, `build.rs`, `src/*`, `assets/input.css`, `public/_headers`, `worker/*`, `wrangler.jsonc`, `scripts/check_export.sh`)
- `ui/reference/shadcn-ui/apps/v4/` (`lib/config.ts`, `content/docs/**`, `components/component-preview.tsx`)
- `ui/reference/shadcn-svelte/docs/` (`src/lib/navigation.ts`, `_headers`, `components/component-preview.svelte`)

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Independent `site/` Workspace, Config, Assets & Cloudflare Worker (Task C1.1)
- Create standalone Cargo workspace at `ui/shadcn-dioxus/site/` (`[workspace]`, excluded from root `ui/shadcn-dioxus/Cargo.toml`):
  - `site/Cargo.toml`: `name = "shadcn-dioxus-site"`, `publish = false`, `edition = "2024"`, features `web = ["dioxus/web"]` & `server = ["dioxus/server", "dep:tokio"]`; deps: `dioxus = { version = "0.8.0-alpha.4", features = ["fullstack", "router"] }`, `dioxus-icons = "0.2.0-alpha.4"`, `monoxus = "0.2.3"`, `shadcn-dioxus = { path = ".." }`, `shadcn-dioxus-registry = { path = "../crates/registry" }`, `shadcn-dioxus-schema = { path = "../crates/schema" }`, `serde_json = "1.0"`, optional `tokio = { version = "1", default-features = false, features = ["sync"], optional = true }`; `[build-dependencies] pulldown-cmark = { version = "0.12", default-features = false, features = ["html"] }`; `[target.'cfg(target_arch = "wasm32")'.dependencies]` matching `monoxus/site/Cargo.toml:23-40`; `[profile.dev]` & `[profile.release]` matching `monoxus/site/Cargo.toml:48-59`.
  - `site/Dioxus.toml`: `name = "shadcn-dioxus-site"`, `asset_dir = "assets"`, `public_dir = ""`, `tailwind_input = "assets/input.css"`, `tailwind_output = "assets/tailwind.css"`.
  - `site/index.html`: pre-paint `.dark` script using `shadcn-dioxus-theme` `localStorage` key (hydration-safe, matching `monoxus/site/index.html`).
  - `site/.gitignore`: ignore `target/`, `dist/`, `assets/tailwind.css`, `public/docs/`, `public/r/`, `public/schema/`, `public/llms.txt`, `public/search-index.json`, `public/sitemap.xml`, `public/robots.txt`, `.wrangler/`.
  - `site/assets/input.css`: imports canonical Tailwind v4 + `monoxus v0.2.3` `@custom-variant` + OKLCH tokens from `../../crates/registry/assets/shadcn.css` (or layers site vars `--header-height: 71px`, `.hl-*` syntax highlighting, `.prose-shadcn` typography cleanly on top).
  - `site/assets/favicon.svg`: copied from `ui/shadcn-dioxus/assets/icon.svg`.
  - `site/wrangler.jsonc`: `name = "shadcn-dioxus-site"`, `assets.directory = "./dist"`, `run_worker_first = ["/docs", "/docs/*", "/r/*"]`.
  - `site/public/_headers`: security headers + immutable `/assets/*` + `/r/*` CORS headers (`Access-Control-Allow-Origin: *`, `Access-Control-Allow-Methods: GET, OPTIONS`, `Access-Control-Allow-Headers: Content-Type`) + `/docs/*` `Vary: Accept`.
  - `site/worker/{index.ts,redirects.ts,index.test.ts,redirects.test.ts}` (`DEC-C1-03`):
    - `/docs` -> `308 /docs/installation`
    - `/r/*`: `OPTIONS` -> `204` w/ CORS headers; `GET`/`HEAD` -> fetch `env.ASSETS` + explicitly attach CORS headers.
    - `/docs/*`: `Accept: text/markdown` / `text/x-markdown` -> rewrite to `<path>.md` + `Vary: Accept`.
    - Node test suite (`node --test site/worker/*.test.ts`) verifying redirects, `/r/*` CORS (`GET` + `OPTIONS`), and markdown content negotiation.
  - `site/scripts/check_export.sh`: adapted from `monoxus/site/scripts/check_export.sh` checking `shadcn-dioxus-site*` assets, SSG HTML routes, `llms.txt`, `search-index.json`, `sitemap.xml`, and `public/r/index.json`.

### 1.2 `site/build.rs` Shortcode/Markdown/Index Compiler & Initial Docs Content (Task C1.2)
- `site/build.rs` (`DEC-C1-02`):
  - Read parent crate version from `../Cargo.toml` (`SHADCN_DIOXUS_VERSION`).
  - Bootstrap placeholder `assets/tailwind.css` if absent so `asset!("/assets/tailwind.css")` compiles cleanly before `dx build`.
  - Parse frontmatter (`title`, `description`, `section`, `order`) across `site/content/**` covering:
    - Root docs: `content/docs/{introduction,installation,components-json,theming,cli,dark-mode,changelog}.md`
    - Nested Installation docs: `content/docs/installation/{web,fullstack,native,manual}.md`
    - Nested Dark Mode docs: `content/docs/dark-mode/{web,native}.md`
    - Nested Registry docs: `content/docs/registry/{index,getting-started,namespace,registry-json,registry-item-json}.md`
    - Flat Components docs: `content/components/button.md` (seeded with live `<ComponentPreview name="button-demo" />` + `<ComponentSource name="button" />` + `<Callout>` + `<Steps>`, ready to scale across Waves B1–B6 by dropping new `.md` files).
  - Line-oriented fenced-code-aware shortcode pre-scanner emitting typed `&'static [DocBlock]`:
    - `DocBlock::Html(&'static str)`
    - `DocBlock::ComponentPreview { name: &'static str, description: Option<&'static str> }`
    - `DocBlock::ComponentSource { name: &'static str, title: Option<&'static str> }`
    - `DocBlock::Callout { kind: &'static str, html: &'static str }`
    - `DocBlock::Steps(&'static [DocBlock])`
  - Shared `slug_counts` + H2/H3 TOC extraction across segmented markdown runs; syntax highlighter supporting `rust`, `toml`, `css`, `bash`, `json`.
  - Scan `site/src/demos/*.rs` for `highlighted_demo(name)` and `../src/*.rs` + `../crates/registry/src/{utils,icons}.rs` (+ `../crates/registry/src/ui/*.rs` as Wave B adds them) for `component_source(name)` / `highlighted_component_source(name)`.
  - Generate `OUT_DIR/docs_gen.rs` and write clean LLM-ready `public/docs/**/*.md`, `public/llms.txt`, `public/search-index.json`, `public/sitemap.xml`, `public/robots.txt`.
- `site/src/docs_data.rs` & `site/src/lib.rs`: typed `DocBlock`, `DocPage`, `TocEntry`, `NavSection`, `NavItem`, `SearchEntry` structs + `include!(concat!(env!("OUT_DIR"), "/docs_gen.rs"))` + unit tests proving shortcode parsing (incl. ignoring tags inside fenced code blocks), nested slug resolution (`/docs/installation/web`, `/docs/components/button`), TOC deduplication, and `public/` artifact generation.

### 1.3 `site/src/` App Shell, SSG Main, Router, Theme, Components, Demos & Pages (Task C1.3)
- `site/src/main.rs` (`DEC-C1-04`): `#[cfg(not(feature = "server"))] dioxus::launch(App)` + `#[cfg(feature = "server")]` axum server with `IncrementalRendererConfig` + 1-permit `tokio::sync::Semaphore` + `#[server(endpoint = "static_routes")] async fn static_routes()`.
- `site/src/routes.rs` (`DEC-C1-01`):
  - `/` (`Home`)
  - `/docs` (`DocsRedirect` -> `/docs/installation`)
  - `/docs/components` (`ComponentsIndex` — flat card grid of all documented components)
  - `/docs/:..slug` (`DocPage` — resolves `/docs/<slug>`, `/docs/installation/<target>`, `/docs/dark-mode/<target>`, `/docs/registry/<topic>`, `/docs/components/<name>`, falling back to `NotFound`)
  - `/:..segments` (`NotFound`)
- `site/src/theme.rs`: hydration-safe `ThemeContext(Signal<Option<ThemeMode>>)` initialized to `None`, `localStorage` (`shadcn-dioxus-theme`), `prefers-color-scheme`, `copy_to_clipboard`.
- `site/src/components/`:
  - `docs_layout.rs` (sticky header + left `SidebarNav` + `Outlet` + sticky right `ScrollArea` TOC + `DocsPager` + `{()}` hydration anchors)
  - `site_header.rs`, `sidebar_nav.rs`, `doc_page_header.rs`, `page_head.rs` (server `VNode::empty()` + WASM upsert)
  - `search_dialog.rs` (`Cmd+K`/`Ctrl+K`/`/` global listener + `monoxus::Dialog` + `monoxus::ScrollArea` + static search index)
  - `component_preview.rs`: 4-tab `monoxus::Tabs` (`Preview` live demo, `Code` highlighted demo source + copy, `CLI` `shadcn-dioxus add <slug>` + copy, `Manual` highlighted component source + copy)
  - `component_source.rs`, `callout.rs`, `doc_renderer.rs` (renders `&'static [DocBlock]` recursively including `Steps`), `icons.rs`.
- `site/src/demos/{mod.rs, button_demo.rs}`: `register_demos!` macro seeded with `button-demo` rendering `shadcn_dioxus::Button`.
- `site/src/pages/{mod.rs, home.rs, components_index.rs, doc_page.rs, not_found.rs}`.

---

## 2. Failure-Mode Verification Assertions (Task C1.4)

1. **Worker Edge Tests**: `node --test site/worker/*.test.ts` passes (redirects `/docs` -> `308 /docs/installation`, `/r/*` `OPTIONS` 204 + `GET` `Access-Control-Allow-Origin: *`, `/docs/*` `Accept: text/markdown` -> `.md` + `Vary: Accept`).
2. **Site Unit & Build Pipeline Tests**: `cargo test --manifest-path site/Cargo.toml --features server` passes (proving `build.rs` shortcode AST ignores fenced code blocks, nested slugs resolve, `static_routes()` includes `/`, `/docs/installation/web`, `/docs/components`, `/docs/components/button`, and `public/{llms.txt,search-index.json,sitemap.xml}` exist).
3. **Dual-Feature Compile Check**: `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown` AND `cargo check --manifest-path site/Cargo.toml --features server` both exit 0 with zero errors.
4. **End-to-End Registry -> Site Output Proof**: `cargo run -p xtask -- build-registry --output site/public/r` succeeds cleanly, producing `site/public/r/index.json` + 8 styles + `site/public/schema/*.json`.
5. **Read-Only Conformance Audit**: Independent `c1-auditor` (`gemini-4-neon-high`) verifies all Wave C1 deliverables against this ledger before commit.
