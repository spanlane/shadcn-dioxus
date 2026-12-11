# Exhaustive Feature & Remediation Ledger: Phase 4 — QA Round-2 14 Discoveries

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/phase4_qa_round2_remediation_ledger.md`  
**Workstream**: Full remediation of all 14 user QA Round-2 discoveries (`#1`–`#14`) from hands-on Web & Native inspection (`qa_round2_14_discoveries_scout_report.md`, Swarm `#262`–`#265`, video `media_1796924445330_6eec12cf.mov`)  
**Truth State**: `[verified — complete]` *(User approved `1-A`, `2-A`, `3-A`; Stage 4A/4B/4C verified across `blitz-wt-dogfood`, `ui/ui-sdk`, `ui/monoxus`, and `ui/shadcn-dioxus` with read-only Swarm conformance audit PASS and live `ego-browser` DOM proof)*  
**Reference Baselines**:
- `ui/reference/shadcn-ui` (`apps/v4/lib/fonts.ts`, `apps/v4/mdx-components.tsx`, `apps/v4/components/chart-iframe.tsx`, `apps/v4/registry/bases/radix/ui/{select,alert-dialog,drawer,dialog,sheet,popover,dropdown-menu,context-menu,menubar,navigation-menu}.tsx`, `apps/v4/registry/styles/style-*.css`, `apps/v4/examples/radix/*.tsx`)
- `ui/reference/radix-ui` (`packages/react/select/src/select.tsx`, `packages/react/menu/src/menu.tsx`, `packages/react/navigation-menu/src/navigation-menu.tsx`)
- `ui/reference/base-ui` (`packages/react/src/combobox/root/AriaCombobox.tsx`)
- `DioxusLabs/blitz` (`packages/blitz-dom/src/{stylo_to_kurbo.rs,net.rs,document.rs}`, `packages/blitz-paint/src/{text_decorations.rs,text/parley.rs}`, `packages/blitz-net/src/lib.rs`)

---

## 1. Locked Decisions (`1-A`, `2-A`, `3-A`)

| ID | Items | Locked Contract |
|---|---|---|
| **P4-DEC-01** | `#2`, `#3`/`#6b`, `#9` (`3-A`) | Check upstream `DioxusLabs/blitz` issues/PRs first; land 3 isolated droppable dogfood commits on `blitz-wt-dogfood` (`dogfood/scroll-and-dir`) with matching `spanlane/blitz` `[Tracking]` issues (and concise upstream PR/issue drafts verified via `gh-publish.sh check`, held for user approval): (a) `blitz-paint` inline `<span>` `effects.opacity` accumulation (`text_decorations.rs`, `text/parley.rs`); (b) `blitz-dom/src/stylo_to_kurbo.rs:73` accept Z-only scale/translate matrices instead of strict `t.is_2d()` (plus `scale3d(..., ..., 1)` & `animation-timing-function: var(--tw-ease, ease);` in `shadcn.css`/`input.css`); (c) `blitz-dom/src/{net.rs,document.rs}` carry pre-redirect `request_url` on `ImageHandler` through `ResourceLoadResponse` so HTTP 302-redirected `<img>` loads resolve `pending_images` and fire `DomEventData::Load`. |
| **P4-DEC-02** | `#5` (`1-A`) | Implement Radix-style `SelectPosition::{ItemAligned, Popper}` in `monoxus::select::SelectContent` (aligning selected item over trigger text, clamping to viewport, falling back when needed) and restore `SelectPosition::ItemAligned` default in `shadcn-dioxus` + `demos/select/align_item.rs`. Fix all 4 additional defects: `outline: none` on floating `SelectContent`, suppress `animation-name: none` during `Measuring`, open mouse primary button on `onpointerdown` + `prevent_default()`, and keep initial highlight `None` when unselected on mouse open. |
| **P4-DEC-03** | `#6a`, `#3`/`#8` (`2-A`) | Gate `monoxus/src/menu/runtime.rs:1483-1504` `start_window_blur_monitor` behind `dismiss_on_window_blur: bool` (default `false` for `shadcn-ui` v4 parity; opt-in `true` for Radix 2.2.1 parity). Keep `visibility: hidden` + `animation-name: none` in `monoxus/src/menu/components/content.rs:170-174` during `FloatingReadiness::Measuring`. |
| **P4-DEC-04** | `#10` | Default `ComboboxProps::allow_deselect = false` in `shadcn-dioxus/crates/registry/src/ui/combobox.rs:125`; in `ui-sdk/src/combobox/state.rs:380-385` return `Some(target_label.to_string())` when `!allow_deselect`; in `monoxus/src/combobox/components/root.rs:431,458-466` reconcile uncontrolled `input_value` to `selected_label` / `""` on close exit completion and fix controlled reopen check. |
| **P4-DEC-05** | `#12` | Remove competing keyframe classes (`data-open:animate-in data-closed:animate-out data-closed:zoom-out-90 data-open:zoom-in-90 duration-100`) from `.cn-navigation-menu-viewport` across all 8 `style-*.css`; in `monoxus/src/navigation_menu/components/viewport.rs:320-327` emit `data-instant` on Frame 0 and suppress `data-starting-style` on mid-exit reopen; align `site/src/demos/navigation_menu/{demo,rtl}.rs` with `shadcn-ui` (featured `Getting started` hero card + `With Icon` 4th item). |
| **P4-DEC-06** | `#13` | Eliminate 4 Web `Dialog`/`CommandDialog` open bottlenecks: (1) avoid double full-page `shield_others_web` before portal teleport and measure scrollbar width before DOM mutation; (2) switch `CommandViewport` to passive `ResizeObserver` without synchronous `measure_element_without_animation` reflow; (3) stop redundant `Dialog` ID signal writes (`None -> Some(default_id)`) and title/description render-time re-render cascades; (4) fast-path static internal `cn`/`cn2` pairs. |
| **P4-DEC-07** | `#1`, `#4`, `#7`, `#8`, `#11`, `#14` | (a) Self-host Geist & Geist Mono variable `.woff2` in `site/assets/fonts/` with `<link rel="preload">` + `@font-face` + pre-paint `font`/`font_heading` preset decode in `site/index.html`, and fade in `/view/:style/sidebar-07` iframe after load (`#1`, `#14`). (b) Replace broken double-`.group/alert-dialog-content` `@apply` in all 8 `style-*.css` with explicit `@media (min-width: 40rem)` rule; fix `drawer_header_class` (`text-center md:text-start`); restore `:root` neutral tokens (`oklch(0.145 0 0)` / `oklch(0.205 0 0)`); align `ContextMenu`, `Drawer`, `AlertDialog`, `Dialog`, `Popover` demos + `context_menu.rs:401` `|| props.keep_mounted` (`#4`, `#7`, `#8`). (c) Drive overflow-aware `data-scroll-fade-top` / `data-scroll-fade-bottom` on `DocsSidebar` and `DocsTableOfContents` so Blitz Native fades only actually overflowing scroll containers (`#11`). |

---

## 2. Bounded Work Stages & Verification Criteria

- **Stage 4A (`blitz-wt-dogfood`, `ui/ui-sdk`, `ui/monoxus`)**:
  - `blitz-dom --lib` + `blitz-paint --lib` unit tests covering `#2`, `#3`/`#6b`, `#9`, committed as 3 isolated droppable commits + downstream `spanlane/blitz` `[Tracking]` issues.
  - `ui/ui-sdk/scripts/verify.sh` (`#![no_std]`, zero brand leaks, unit + doc tests).
  - `ui/monoxus` full native `nextest` + `wasm32` check covering `select` (`ItemAligned` + 4 fixes), `menu` (`dismiss_on_window_blur` + `Measuring` gate), `navigation_menu` (Frame-0 `data-instant` + mid-exit reopen), `combobox` (re-select & close reconcile), `dialog` + `command` (single modal shield, no `CommandViewport` forced layout, reduced re-renders).
- **Stage 4B (`ui/shadcn-dioxus`)**:
  - `crates/registry`, `xtask` + `build-registry`, `cli`, `site` (`build_styles.sh`, host tests, `wasm32` check, `worker` tests, `native` binary build).
- **Stage 4C (Read-Only Swarm Conformance Audit + Live `ego-browser` Web & Native Proof)**:
  - Verify all 14 items empirically in live DOM / Native window, update Truth State to `[verified — complete]`, and keep both Web (`:8085`) and Native running for user QA.
