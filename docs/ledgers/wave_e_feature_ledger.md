---
title: Wave E Exhaustive Feature Ledger — Cross-Host Web & Blitz Native Parity Gates
spec_uid: 01M8S8HX98ZVXMJ01TM6GMGY5J
phase: Phase 5 (track-e-parity)
status: runtime-proven
---

# Wave E Exhaustive Feature Ledger (Web `ego-browser` <-> Blitz Native)

Authoritative feature surface for `01M8S8HX98ZVXMJ01TM6GMGY5J` covering Blitz CSS/Vello dual-host fallbacks, expanded `tests/gui/` parity manifests, the 6-test Blitz Native `blitz-test-harness` parity suite (`tests/native_parity_test.rs`), `#wave-e-parity-section` in `examples/playground/main.rs`, and live Chromium (`ego-browser`) proofs across `examples/playground` and `site/`.

## Scope & Reference Sources

- **Host Parity Spec**: `01M8S8HX98ZVXMJ01TM6GMGY5J` (`AC-1`, `AC-2`, `AC-3`).
- **Workspace Suites**: `tests/native_{ac4,b4,b5,b6,parity}_test.rs`, `tests/gui/{gui.toml,button/,parity-layout/,parity-overlays/}`, `examples/playground/main.rs`, `site/`.
- **Decision References**: `DEC-E-01`, `DEC-E-02`, `DEC-E-03` in `docs/DECISION_LOG.md`.

## Exhaustive Feature Matrix

| ID | Parity Gate / Surface | Target Module(s) | Ownership | Status | Verification Proof |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `E-F01` | Blitz/Vello plain-CSS `.cn-menu-translucent` opaque fallback & `:focus-visible` outline fallback in `SHADCN_BASE_CSS` (preserving toaster `outline: none`) | `crates/registry/assets/shadcn.css` | `e-fallbacks-playground` | `[runtime-proven]` | Blitz Native (`native_parity_test.rs`) + Web `ego-browser` + `styles.rs` guardrail test |
| `E-F02` | `Alert` `has_icon` `grid` fix + explicit `:has()` fallback props (`has_content`/`has_field`/`has_inset`) on `Field`, `FieldLabel`, `SidebarProvider` | `crates/registry/src/ui/{alert.rs,field.rs,sidebar.rs}` | `e-fallbacks-playground` | `[runtime-proven]` | Blitz Native (`native_parity_test.rs`) + `xtask build-registry` |
| `E-F03` | `#wave-e-parity-section` in `examples/playground/main.rs` + `tests/gui/parity-{layout,overlays}/manifest.toml` | `examples/playground/main.rs`, `tests/gui/parity-{layout,overlays}/manifest.toml` | `e-fallbacks-playground` | `[runtime-proven]` | Live Web `ego-browser` on `dx serve --example playground --port 8080` |
| `E-F04` | Blitz Native zero-layout-collapse matrix across Waves B1–B6 + Wave M (`:has()`-affected components, charts, tables, overlays) | `tests/native_parity_test.rs` | `e-native-tests` | `[runtime-proven]` | `cargo test --features native --test native_parity_test` |
| `E-F05` | Blitz Native `.dark` OKLCH color shift, focus-ring visibility (`outline` non-`None`), Sonner toast mount, translucent menu legibility (`alpha > 0.5`), inline `usvg` icons, Pretendard font bounds | `tests/native_parity_test.rs` | `e-native-tests` | `[runtime-proven]` | `cargo test --features native --test native_parity_test` + `native_{ac4,b4,b5,b6}_test` |
| `E-F06` | Live Web `ego-browser` playground proof (`#wave-e-parity-section`, `.dark` toggle, `document.activeElement` focus ring, Sonner toast, translucent menu, zero console errors) | `examples/playground/main.rs` | `coordinator` | `[runtime-proven]` | `ego-browser nodejs` against `http://127.0.0.1:8080` |
| `E-F07` | Live Web `ego-browser` `site/` 9-route showcase proof (`/`, `/docs/components/button`, `/colors`, `/create`, `/blocks`, `/view/vega/dashboard-01` style restore, `/charts/area`, `/examples/rtl`, `/docs/forms`) | `site/` | `coordinator` | `[runtime-proven]` | `ego-browser nodejs` against `http://127.0.0.1:8082` |

## Locked Selector Contract (`examples/playground/main.rs` <-> `ego-browser` <-> `tests/gui/`)

- Section wrapper: `#wave-e-parity-section` (with `class: if dark() { "dark" } else { "" }` and `data-theme="light"|"dark"`)
- Controls: `#parity-dark-toggle`, `#parity-focus-btn` (`data-gui-test-id="parity-focus-btn"`), `#parity-toast-btn`, `#parity-translucent-menu-trigger`, `#parity-translucent-menu-content`
- Parity matrix cards: `[data-parity-card="<name>"]` covering `card`, `input-group`, `field`, `button-group`, `item`, `empty`, `alert`, `badge`, `checkbox`, `switch`, `radio-group`, `tabs`, `accordion`, `progress`, `meter`, `toolbar`, `rating-group`, `date-field`, `time-field`, `chart`, `data-table`
- Inline icon strip: `[data-parity-icons]` containing rendered Lucide SVG icons (`width > 0 && height > 0`)
