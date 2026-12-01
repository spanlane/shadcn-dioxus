# `shadcn-dioxus` Component Capability & Handoff Ledger Index

This directory maintains the Single Source of Truth (SSoT) macroscopic roadmap, styling, composition, and cross-layer handoff capability ledgers for `shadcn-dioxus`.

- **Macroscopic Master Roadmap & Feature Ledger**: [`shadcn_dioxus_master_roadmap.md`](./shadcn_dioxus_master_roadmap.md) (`ah work`: `01M83Z4FZSDZH7VPFG4NAQS3TP`, `[ledger-pending-approval]`)

Per workspace governance (`AGENTS.md`), every styled component in `shadcn-dioxus` builds strictly atop zero-style headless primitives from `monoxus` and requires an explicit capability ledger before implementation and dual-host (`Web` + `Blitz Native`) visual parity sign-off.

---

## Architectural Layering

| Layer | Crate / Workspace Path | Responsibility | Verification Tools |
|---|---|---|---|
| **Engine Substrate** | `blitz` (`blitz-dom`, Stylo, Taffy, Parley, Vello) | CSS cascade, custom properties, inline text layout (`CHROMIUM_LINE_BREAK_OVERRIDE`), fixed-position geometry, animation/transition events. | `cargo test -p blitz-dom`, `blitz-host` |
| **Headless Primitive** | `monoxus` ([`../../monoxus/src/`](../../monoxus/src/)) | State machines, WAI-ARIA roles & live regions, focus management, keyboard hotkeys, pointer gestures, DOM measurement, CSS variable & `data-*` publication. | `cargo test -p monoxus`, `ego-browser`, `blitz-host` |
| **Styled Component & Theme** | `shadcn-dioxus` ([`../src/`](../src/)) | Drop-in ergonomics, Tailwind v4 utilities, shadcn CSS design tokens, keyframes, hover gap-bridges, Lucide SVG icons, `theme`/`rich_colors`/`invert` variants. | `dioxus-gui-test --mode parity`, `ego-browser`, `blitz-host` |

---

## Component Capability Ledgers

| Component Family | `shadcn-dioxus` Ledger | `ah work` Spec & Task SSoT | Upstream `monoxus` Headless Ledger & Prerequisites | Reference Baselines | Current Status |
|---|---|---|---|---|---|
| **Button** | [`shadcn_button_styling_capability_ledger.md`](./shadcn_button_styling_capability_ledger.md) | Spec: `01M4Z020NEFWZFA938AK43WEP0`<br>Task: `01M4Z021F7KX8AJ94C88VHDVMT` (`done`) | Native `<button type="button">` ([`../src/button.rs`](../src/button.rs)) | [`button.tsx`](../../reference/shadcn-ui/apps/v4/registry/new-york-v4/ui/button.tsx), [`button.svelte`](../../reference/shadcn-svelte/docs/src/lib/registry/ui/button/button.svelte) | Phase 7 primary button parity slice verified (`done`); full variant/size matrix deferred |
| **Toast / Sonner (`<Toaster />`)** | [`shadcn_toast_styling_capability_ledger.md`](./shadcn_toast_styling_capability_ledger.md) | Spec: `01M7BTR87GMCWVGDH8YQZB1FY3`<br>Task: `01M7BTR8FNX62N461B3Q6837YJ` (`todo`, unblocked) | Ledger: [`../../reference/toast_feature_ledger.md`](../../reference/toast_feature_ledger.md) ([`sonner-matrix.md`](../../reference/sonner-matrix.md))<br>Prerequisites (all `done`):<br>- Spec `01M7BTQG4PQ37CQ07SAM4YAF94` (`01M7BTQGZQ4SDTR4H1BVT04W5W`)<br>- Wave 1B `01M7C6YCFVEFWEANSSH9CBS92Z` / `01M7C6YTZS93S1METKCJPKJK22`<br>- Option B `01M7CERA8NMHZ3ZSMQ0Q49J4FV`<br>- Parallel `Delay` timers `01M7CMFHW4V2V3X375AFM0PQKZ`<br>- Focus & `<ol>` outline `01M7D01CYYPNW2CK0YQYBMNZ53` | [`sonner.tsx`](../../reference/shadcn-ui/apps/v4/registry/new-york-v4/ui/sonner.tsx), [`toast.tsx`](../../reference/shadcn-ui/apps/v4/registry/bases/base/ui/toast.tsx), [`sonner.md`](../../reference/shadcn-svelte/docs/content/components/sonner.md), [`styles.css`](../../reference/sonner/src/styles.css) | Ledger approved; all `/monoxus` prerequisites completed (`done`); unblocked in `todo`. Per [`shadcn_toast_styling_capability_ledger.md`](./shadcn_toast_styling_capability_ledger.md) Section 4 Notes 6 & 7, implementing `ah:01M7BTR8FNX62N461B3Q6837YJ` must co-apply the `monoxus/src/toast/components/root.rs` (`measure_toast_auto_height` -> `next_frame().await` -> `is_mounted.set(true)`) entrance transition mount ordering + live Web/Native verification and enforce `outline: none` on `0px`-height `<ol data-sonner-toaster>`. Note: `shadcn-dioxus/Cargo.toml` currently still uses the initial `dioxus = "0.7.0"` scaffold and will wire workspace `monoxus` when `ah:01M7BTR8FNX62N461B3Q6837YJ` starts. |

---

## Cross-Host GUI Parity Suite

All `shadcn-dioxus` visual parity scenarios are configured in [`../tests/gui/gui.toml`](../tests/gui/gui.toml) and executed via `dioxus-gui-test`:

```bash
dioxus-gui-test test \
  --suite shadcn-dioxus/tests/gui \
  --package shadcn-dioxus \
  --mode parity \
  --host-mode supervised
```
