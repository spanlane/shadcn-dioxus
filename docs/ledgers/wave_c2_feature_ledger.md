# Wave C2 Exhaustive Feature Ledger: 8-Style Switcher, `/colors`, `/create` Studio & Worker `/init`

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_c2_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8HX7TA6HTSSD5V0JMKGCE` (`Wave C2`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified via `schema` 16/16 + `xtask` 12/12 + `site/` server 9/9 + `site/` web `wasm32` + Worker `node --test` 35/35 + `c2-auditor` audit with both blocking defects resolved; live browser sweep deferred to Wave E; decisions recorded in `docs/DECISION_LOG.md` `DEC-C2-01..04`)  
**Reference Baselines**:
- `crates/schema/src/preset.rs` (V1 40-bit `'a'` & V2 51-bit `'b'` Base62 codec)
- `xtask/src/themes_colors.rs` (7 base colors, 24 themes, OKLCH light/dark maps)
- `reference/shadcn-ui/apps/v4/registry/_legacy-colors.ts` (26 Tailwind v4 palettes x 11 shades)
- `reference/shadcn-ui/apps/v4/app/(create)/` & `app/init/`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 SSoT Theme Catalog & Preset Resolver (`crates/schema/src/themes.rs`, `DEC-C2-01`)
- Move `ThemeDef`, `BASE_COLOR_NAMES` (7), `THEMES` (24 OKLCH light/dark maps), `base_color_names()`, `all_themes()`, `find_theme(name)`, `resolve_theme_vars(config: &PresetConfig) -> ResolvedThemeVars { light, dark, theme }`, and `font_css_family(font)` into `crates/schema/src/themes.rs` and re-export from `crates/schema/src/lib.rs`.
- Refactor `xtask/src/themes_colors.rs` to delegate directly to `shadcn_dioxus_schema::themes` (zero duplication; existing `xtask` & `schema` unit tests stay green + add `resolve_theme_vars` unit tests covering `gray -> neutral` fallback, `menu_accent == "bold"`, radii, and `v1` chart color mapping).

### 1.2 Zero-Reload 8-Style + Theme Context & CSS Wiring (`site/`, `DEC-C2-02`)
- Add `"CssStyleDeclaration"`, `"History"`, `"Location"`, `"UrlSearchParams"` to `site/Cargo.toml` `wasm32` `web-sys` features.
- Author `site/src/design_system.rs` (`DesignSystemContext`, `DesignSystemProvider`, `use_design_system`, `STYLE_OPTIONS` for all 8 styles `nova/vega/maia/lyra/mira/luma/sera/rhea`, `apply_design_system_to_dom`, `?preset=` + `?mode=` URL hydration, `localStorage["shadcn-dioxus-preset"]` persistence, `history.replaceState` URL sync without reload, dynamic Google Fonts `<link>` injection).
- Update `site/assets/input.css` (`@custom-variant data-empty`, `@source "../../crates/registry/src";`, lightweight `tw-animate-css` `@utility` shims, `@import "../../crates/registry/styles/style-*.css" layer(base);`) and `site/index.html` (default `style-nova` class + inline FOUC preset class bootstrap).
- Update `site/src/main.rs` to mount `DesignSystemProvider` inside `ThemeProvider`.
- Update `site/src/components/site_header.rs` to add compact 8-style live switcher dropdown/select + `Colors` (`/colors`) and `Create` (`/create`) nav links in desktop header and mobile menu.

### 1.3 `/colors` Palette Explorer & `/preview/:name` (`site/`, `DEC-C2-03`)
- Author `site/src/palette.rs`: all 26 Tailwind v4 palettes x 11 shades (286 swatches with exact `scale`, `hex`, `rgb`, `hsl`, `oklch`), `ColorFormat` (`Oklch`, `Hex`, `Rgb`, `Hsl`, `CssVar`, `ClassName`), WCAG luminance text-contrast helper, pure unit tests validating 26x11 completeness & format strings.
- Author `site/src/pages/colors.rs` (`/colors`): format selector (`localStorage` persisted), palette anchor navigation, 26 palette strips x 11 swatches, one-click clipboard copy with `Check` visual feedback.
- Author `site/src/pages/preview.rs` (`/preview/:name`): chromeless full-bleed demo container mounted outside `DocsLayout`, rendering `demos::render_demo(&name)` under active `ThemeProvider` + `DesignSystemProvider`.

### 1.4 `/create` Interactive Preset Studio (`site/src/pages/create.rs`)
- Controls for all V2 `PresetConfig` axes: 8 styles, 7 visible base colors, 24 themes, 24 chart colors, 26 body fonts, 27 heading fonts (`inherit` + 26), 5 radii, 4 menu colors, 2 menu accents, 5 icon libraries.
- Bidirectional URL `?preset=<base62>` sync, Randomize button, Reset button, CLI command copy (`shadcn-dioxus init --preset <code>` and `shadcn-dioxus init https://shadcn-dioxus.com/init?preset=<code>`), and live interactive component preview surface updating instantaneously with zero reload.
- Register `/colors`, `/create`, and `/preview/:name` in `site/src/routes.rs`, `site/src/pages/mod.rs`, and `site/src/docs_data.rs::all_static_routes()` (`"/colors"`, `"/create"`).

### 1.5 Cloudflare Worker `/init?preset=` & `/init.md` (`site/worker/`, `DEC-C2-04`)
- Author `site/worker/preset.ts` (zero-dep pure TS): bit-exact V1 (`'a'`, 40-bit) & V2 (`'b'`, 51-bit) Base62 codec using `BigInt` / `2 ** offset`, embedded 7 base + 24 theme OKLCH maps matching `crates/schema/src/themes.rs`, `parseInitParams`, `buildRegistryBase` (`RegistryItem` JSON with `$schema`, `name`, `extends`, `type: "registry:base"`, `config`, `dependencies`, `registryDependencies`, `cssVars`, `?only=theme|font`), and `buildInitMarkdown`.
- Wire `GET`/`HEAD`/`OPTIONS` `/init` and `/init.md` into `site/worker/index.ts` (with `REGISTRY_CORS_HEADERS` + `400` fail-closed validation on invalid preset/query param) and add `"/init"`, `"/init.md"` to `site/wrangler.jsonc` `run_worker_first`.
- Add `site/worker/preset.test.ts` and extend `site/worker/index.test.ts` + `site/worker/redirects.test.ts`; verify via `cd site && node --test worker/*.test.ts`.

### 1.6 Verification & Read-Only Conformance Audit
- Serialized `cargo test --workspace`, `cargo test --manifest-path site/Cargo.toml --features server`, `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown`, and `cd site && node --test worker/*.test.ts`.
- Read-only Conformance Audit (`c2-auditor`, `gemini-4-neon-high`).

---

## 2. Empirical Verification Evidence
- `cargo test -p shadcn-dioxus-schema -p xtask`: 28 passed, 0 failed (`16` schema including 7 SSoT `themes` tests + `12` xtask).
- `cargo test --manifest-path site/Cargo.toml --features server`: 9 passed, 0 failed (including 26x11 palette completeness, format values, WCAG contrast, static routes).
- `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown`: exit 0.
- `cd site && node --test worker/*.test.ts`: 35 passed, 0 failed (bit-exact V1/V2 Base62 codec vectors, `/init?preset=`, `?only=theme|font`, `400` fail-closed, CORS, `/init.md`, `wrangler.jsonc`).
- Read-only Conformance Audit (`c2-auditor`, board `#197`): 2 blocking defects (`colors.rs` `localStorage` persistence + `preset.ts` V1 `gray` chart fallback) fixed and re-verified.
