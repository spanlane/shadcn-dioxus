# shadcn-dioxus Toast / Sonner Styling & Handoff Capability Ledger

**Domain**: `ui/shadcn-dioxus`  
**`ah work` Spec UID**: `01M7BTR87GMCWVGDH8YQZB1FY3` (`/shadcn-dioxus/01M7BTR87GMCWVGDH8YQZB1FY3` — *Toaster / Sonner Styled Component & Theme Layer*)  
**`ah work` Task UID**: `01M7BTR8FNX62N461B3Q6837YJ` (*Implement shadcn-dioxus Toaster wrapper, CSS variable stack transforms, gap-bridge, icons, and theme parity*)  
**Prerequisite Upstream `/monoxus` SSoT (`done` / `[Runtime-Proven]`)**:
- Spec UID: `01M7BTQG4PQ37CQ07SAM4YAF94` (`done` — *Toast Headless Runtime Convergence, Stack Measurement, and Tooltip Overflow Remediation*)
- Task 1 UID: `01M7BTQGHVSESV610E8D0X0Y3S` (`done` — *Synchronize Toast & shadcn-dioxus capability ledgers and SSoT links*)
- Task 2 UID: `01M7BTQGVJBB13RXAAK9AWGCS8` (`done` — *Remediate monoxus::toast runtime, stack height measurement, hover/focus expand, hotkeys, and Tooltip CSS*)
- Task 3 UID (Prerequisite Verified): `01M7BTQGZQ4SDTR4H1BVT04W5W` (`done` — *Verify dual-host Web (ego-browser) and Native (blitz-host) Toast and Tooltip runtime parity*)
- Wave 1B Convergence Spec / Task UID: `01M7C6YCFVEFWEANSSH9CBS92Z` / `01M7C6YTZS93S1METKCJPKJK22` (`done` — *Monoxus Toast Reference-Grounded Host Convergence — zero `#[cfg(target_arch` in `src/toast/**`, `Document::measure_auto_height` + `content_generation`, `[data-mounted]`, pointer/hotkey/empty-queue focus & hover hygiene, cross-host `observe_visibility_change`*)
- Option B Cross-Host Convergence Spec: `01M7CERA8NMHZ3ZSMQ0Q49J4FV` (`done` — zero `#[cfg]` across `ui/monoxus/src/**` via `oxidase` host abstractions)
- Parallel Timer Remediation Task: `01M7CMFHW4V2V3X375AFM0PQKZ` (`done` — per-toast event-driven `oxidase::time::Delay` countdowns + Web `RafFrameRegistry` batch coalescing under `/oxidase/01M7CMFHEZH8FFVJ9FXSYB94R1`)
- Post-Dismiss Focus & Landmark Outline Task: `01M7D01CYYPNW2CK0YQYBMNZ53` (`done` — pointer vs. keyboard post-dismiss focus separation, `pointer_down_seq` release guard, and `0px`-height `<ol data-sonner-toaster>` `:focus-visible` outline prohibition)

**Companion Engine `/blitz` SSoT (`done`)**:
- Spec UID: `01M7BTP4XHWRJMQ78AA9YYB6DF` (`done` — *Blink/WebKit ASCII Line-Break Parity via Parley CHROMIUM_LINE_BREAK_OVERRIDE*)
- Task UID: `01M7BTP5AGTS2ACJHZ7V0VAGA2` (`done` — upstream PR `DioxusLabs/blitz#1570`, tracking issue `techton7/blitz#10`, PR commit `188150fb46d71ad5bc484b0d90b19de7e2bdcb0f`, `techton/main` commit `ee9ef2d7da324b4dce49012411bc955b1af33879`)
- Downstream Tracking Issues (`OPEN`): `techton7/blitz#11` (input caret blink), `techton7/blitz#12` (`outline-offset` paint parity via upstream `DioxusLabs/blitz#1225`)

**Verified Reference & Upstream Sources**:
- Upstream `monoxus` Feature Ledger: [`../../reference/toast_feature_ledger.md`](../../reference/toast_feature_ledger.md)
- Reference Synthesis Matrix: [`../../reference/sonner-matrix.md`](../../reference/sonner-matrix.md)
- Upstream `monoxus::toast` Module Entry: [`../../monoxus/src/toast/mod.rs`](../../monoxus/src/toast/mod.rs)
- `shadcn-ui` v4 Sonner Wrapper: [`../../reference/shadcn-ui/apps/v4/registry/new-york-v4/ui/sonner.tsx`](../../reference/shadcn-ui/apps/v4/registry/new-york-v4/ui/sonner.tsx)
- `shadcn-ui` v4 Base Toast Stack CSS: [`../../reference/shadcn-ui/apps/v4/registry/bases/base/ui/toast.tsx`](../../reference/shadcn-ui/apps/v4/registry/bases/base/ui/toast.tsx)
- `shadcn-svelte` Sonner Documentation & Wrapper: [`../../reference/shadcn-svelte/docs/content/components/sonner.md`](../../reference/shadcn-svelte/docs/content/components/sonner.md)
- Canonical `sonner` Stylesheet: [`../../reference/sonner/src/styles.css`](../../reference/sonner/src/styles.css)
- Sibling `shadcn-dioxus` Ledger Baseline: [`./shadcn_button_styling_capability_ledger.md`](./shadcn_button_styling_capability_ledger.md)

**Current Truth State**: `Pre-Implementation / Unblocked (todo — upstream ah:01M7BTQGZQ4SDTR4H1BVT04W5W completed & dual-host proven)`

---

## 1. Executive Summary & Architectural Boundary

`shadcn-dioxus` provides the opinionated, Tailwind v4 and CSS-variable themed `<Toaster />` (Sonner) layer built strictly on top of the zero-style headless `monoxus::toast` primitive family:

1. **`monoxus::toast` (Headless Engine Owner)**: Owns the global `TOAST_STORE` (`GlobalSignal<ToastStore>`), FIFO newest-first queue, remaining-duration countdown timers, hover/focus/hidden-page timer suspension, unscaled border-box DOM height measurement, `ToastStackLayout` geometry math, WAI-ARIA landmark (`role="region"`, `F8` hotkey, `Escape` dismissal, focus restoration) and live-region (`role="status"` / `role="alert"`) semantics, pointer capture swipe-to-dismiss reducer, CSS custom property publication, and `data-*` state attributes. Zero colors, Tailwind classes, keyframes, or SVG icons live in `monoxus::toast`.
2. **`shadcn-dioxus` (Styled Presentation & Composition Owner)**: Owns the drop-in `<Toaster />` wrapper component, imperative `toast::*` convenience re-exports, design-token CSS variable bindings (`--popover`, `--popover-foreground`, `--border`, `--radius`), stacked card transforms, collapsed `--front-toast-height` clipping, expanded `::after` hover gap-bridge geometry, entrance/exit/swipe-out keyframes synchronized to `TIME_BEFORE_UNMOUNT` (`200ms`), `theme` / `rich_colors` / `invert` variants, status/close SVG icon slots, and responsive `@media (max-width: 600px)` layout rules across Web (Chromium/WebKit) and Native (Blitz Stylo + Vello).

Upstream `monoxus` remediation (`ah:01M7BTQGVJBB13RXAAK9AWGCS8`), dual-host Web + Blitz Native verification (`ah:01M7BTQGZQ4SDTR4H1BVT04W5W`), and Blitz `parley::CHROMIUM_LINE_BREAK_OVERRIDE` (`ah:01M7BTP5AGTS2ACJHZ7V0VAGA2` / `DioxusLabs/blitz#1570`) are complete (`done`), unblocking implementation of `ah:01M7BTR8FNX62N461B3Q6837YJ` in `shadcn-dioxus`.

---

## 2. Part A: Monoxus Headless Input Contract (Guaranteed by `monoxus::toast`)

With `ah:01M7BTQGVJBB13RXAAK9AWGCS8` and `ah:01M7BTQGZQ4SDTR4H1BVT04W5W` closed (`done`), `monoxus::toast` ([`../../monoxus/src/toast/mod.rs`](../../monoxus/src/toast/mod.rs)) guarantees the following public Rust symbols, CSS custom properties, and DOM `data-*` selectors to `shadcn-dioxus`.

### A.1 Composable Parts, Configuration Types, & Runtime Hooks

| Symbol | Source File | Contract Guaranteed to `shadcn-dioxus` | Upstream Status |
|---|---|---|---|
| `ToastProvider` / `ToastProviderProps` | [`../../monoxus/src/toast/components/provider.rs`](../../monoxus/src/toast/components/provider.rs) | Establishes reactive `ToastConfig` defaults (`duration`, `position`, `hotkey`, `swipe_threshold`, `visible_toasts`, `gap`, `expand`, `close_button`, `pause_when_page_is_hidden`, `offset`, `mobile_offset`, `dir`, `swipe_directions`). | `[Runtime-Proven]` (`done`) |
| `ToastViewport` / `ToastViewportProps` | [`../../monoxus/src/toast/components/viewport.rs`](../../monoxus/src/toast/components/viewport.rs) | Renders `<ol role="region" data-sonner-toaster="true" tabindex="-1">`, consumes measured card heights via `ToastStackLayout::compute`, binds guarded hover/focus expand & pause handlers, clears transient interaction state when the active queue empties, and renders default or custom `children` toast items. | `[Runtime-Proven]` (`done`) |
| `ToastRoot` / `ToastRootProps` | [`../../monoxus/src/toast/components/root.rs`](../../monoxus/src/toast/components/root.rs) | Renders direct `<li data-sonner-toast="" data-mounted="true\|false" tabindex="0">` (no inner wrapper `div`) with `role="status"` (`polite`) or `role="alert"` (`assertive`), natural `Document::measure_auto_height` (`content_generation`-reactive), inline stack/swipe CSS variables (no inline `height:` property), pointer-capture swipe gestures, pointer focus hygiene, swipe immunity on `Loading` / `dismissible=false`, and guarded `Dismissing`-only exit eviction. | `[Runtime-Proven]` (`done`) |
| `ToastTitle` / `ToastTitleProps` | [`../../monoxus/src/toast/components/title.rs`](../../monoxus/src/toast/components/title.rs) | Renders primary title container (`div` with `[data-title]`). | `[Runtime-Proven]` (`done`) |
| `ToastDescription` / `ToastDescriptionProps` | [`../../monoxus/src/toast/components/description.rs`](../../monoxus/src/toast/components/description.rs) | Renders supporting description container (`div` with `[data-description]`). | `[Runtime-Proven]` (`done`) |
| `ToastAction` / `ToastActionProps` | [`../../monoxus/src/toast/components/action.rs`](../../monoxus/src/toast/components/action.rs) | Renders `<button type="button">` with required `alt_text` (`aria-label`), `[data-button]` (primary) or `[data-cancel]` (`cancel: true`), invoking `Callback<ToastActionEvent>`, dismissing unless `event.prevent_default()` is called, and reconciling post-dismiss focus via `handle_post_dismiss_focus`. | `[Runtime-Proven]` (`done`) |
| `ToastClose` / `ToastCloseProps` | [`../../monoxus/src/toast/components/close.rs`](../../monoxus/src/toast/components/close.rs) | Renders `<button type="button" data-radix-toast-announce-exclude="true" data-close-button="">` with configurable `aria_label` and post-dismiss focus reconciliation (`handle_post_dismiss_focus`). | `[Runtime-Proven]` (`done`) |
| `use_toast_runtime`, `TOAST_STORE`, `TIME_BEFORE_UNMOUNT` | [`../../monoxus/src/toast/runtime.rs`](../../monoxus/src/toast/runtime.rs) | Reactive store subscription handle, canonical `GlobalSignal<ToastStore>`, and `Duration::from_millis(200)` exit animation budget constant. | `[Runtime-Proven]` (`done`) |
| `ToastConfig`, `ToastOptions`, `ToastActionData`, `ToastActionEvent`, `ToastPosition`, `ToastDirection`, `ToastOffset`, `ToastType`, `ToastPhase`, `ToastId`, `SwipeDirection` | [`../../monoxus/src/toast/types.rs`](../../monoxus/src/toast/types.rs) | Strongly typed Rust configuration structs, per-toast option overrides, 6-corner position enum, RTL/LTR direction enum, and lifecycle phase state machine. | `[Runtime-Proven]` (`done`) |

### A.2 Imperative Dispatch Surface (`monoxus::toast::toast::*`)

All functions in [`../../monoxus/src/toast/runtime.rs`](../../monoxus/src/toast/runtime.rs) operate against `TOAST_STORE` (including pre-mount dispatches before `<Toaster />` mounts) and will be re-exported directly by `shadcn-dioxus`:

- `toast::message(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId`
- `toast::success(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId`
- `toast::info(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId`
- `toast::warning(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId`
- `toast::error(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId`
- `toast::loading(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId`
- `toast::custom(renderer: impl Fn(ToastId) -> Element + 'static, options: Option<ToastOptions>) -> ToastId`
- `toast::promise(future, loading_msg, success_fn, error_fn) -> Result<T, E>`
- `toast::promise_with_options(future, loading_msg, success_fn, error_fn, options) -> Result<T, E>`
- `toast::dismiss(id: Option<ToastId>)`
- `toast::set_position(position: ToastPosition)`
- `toast::configure(updater: impl FnOnce(&mut ToastConfig))`

### A.3 Headless CSS Custom Properties Contract

Published via [`../../monoxus/src/toast/attrs.rs`](../../monoxus/src/toast/attrs.rs), [`../../monoxus/src/toast/layout.rs`](../../monoxus/src/toast/layout.rs), and [`../../monoxus/src/toast/components/root.rs`](../../monoxus/src/toast/components/root.rs):

| CSS Custom Property | Emitted Element | Value Format & Computation | Styling Role in `shadcn-dioxus` |
|---|---|---|---|
| `--front-toast-height` | `ToastViewport` (`<ol>`) | `auto` pre-measurement, `<px>` once measured (natural `height: auto` border-box height of index `0` toast) | Clamps collapsed non-front cards (`height: var(--front-toast-height)`) so taller background cards never protrude below the front card. |
| `--gap` | `ToastViewport` (`<ol>`) | `<px>` (from `ToastConfig.gap`, default `14px`) | Drives collapsed peek spacing (`calc(var(--lift) * var(--gap) * var(--toasts-before))`) and expanded `::after` hover gap-bridge height (`calc(var(--gap) + 1px)`). |
| `--width` | `ToastViewport` (`<ol>`) | `<px>` (default `356px`, overridable by wrapper) | Sets desktop viewport and card width (`width: var(--width)`). |
| `--offset-top`, `--offset-right`, `--offset-bottom`, `--offset-left` | `ToastViewport` (`<ol>`) | CSS length (from `ToastConfig.offset`, default `32px`) | Positions fixed viewport anchor from desktop window edges. |
| `--mobile-offset-top`, `--mobile-offset-right`, `--mobile-offset-bottom`, `--mobile-offset-left` | `ToastViewport` (`<ol>`) | CSS length (from `ToastConfig.mobile_offset`, default `16px`) | Positions full-width viewport margins inside `@media (max-width: 600px)`. |
| `--height` | `ToastRoot` (`<li>`) | `auto` pre-measurement, `<px>` once measured (natural `height: auto` border-box height of this specific toast via `Document::measure_auto_height`) | Restores each card's intrinsic measured height (`height: var(--height, auto)`) when `data-expanded="true"` without inline `height:` overrides on `<li>`. |
| `--offset` | `ToastRoot` (`<li>`) | `<px>` (`i * gap` when collapsed; `sum(prev_heights) + i * gap` when expanded) | Translates expanded stack items along `--lift` (`translateY(calc(var(--lift) * var(--offset)))`). |
| `--scale` | `ToastRoot` (`<li>`) | Unitless float (`1.000`, `0.950`, `0.900`, ..., clamped `>= 0.700`; `1.000` when expanded) | Scales background cards in collapsed depth stack (`scale(var(--scale))`). |
| `--z-index` | `ToastRoot` (`<li>`) | Integer (`total - index`, descending front-to-back) | Ensures newer toasts stack visually and hit-test above older toasts. |
| `--index` | `ToastRoot` (`<li>`) | Integer (`0`, `1`, `2`, ...) | Zero-based stack ordinal. |
| `--toasts-before` | `ToastRoot` (`<li>`) | Integer (`0`, `1`, `2`, ...) | Multiplies `--lift-amount` in collapsed stack transform. |
| `--swipe-amount-x`, `--swipe-amount-y`, `--drag-offset` | `ToastRoot` (`<li>`) | `<px>` (unconditionally emitted: `0px` at rest, active pointer delta with rational falloff damping during drag) | Drives live drag translation (`translate(var(--swipe-amount-x, 0px), var(--swipe-amount-y, 0px))`) and swipe-out `@keyframes` start offsets. |

### A.4 Headless `data-*` Selector Contract

| Selector / Attribute | Element | Values | Guaranteed Meaning |
|---|---|---|---|
| `[data-sonner-toaster]` | `ToastViewport` / `<Toaster />` | `""` / `"true"` | Root viewport selector for theme and corner anchoring rules. |
| `[data-sonner-toast]` | `ToastRoot` (`<li>`) | `""` | Canonical card selector matching Sonner CSS rules. |
| `[data-mounted]` | `ToastRoot` (`<li>`) | `"true"` \| `"false"` | `"false"` on initial pre-mount render; currently set synchronously to `"true"` inside `onmounted` (`ui/monoxus/src/toast/components/root.rs:441`) before `next_frame().await`. See **Section 4, Note 6** for the 1-frame deferral requirement if same-frame style coalescing skips the `[data-mounted="false" -> "true"]` entrance CSS `transition`. |
| `[data-state]` | `ToastRoot` (`<li>`) | `"open"` \| `"closed"` | `"open"` while `ToastPhase::Active`; `"closed"` during `ToastPhase::Dismissing` (`200ms` exit window). |
| `[data-type]` | `ToastRoot` (`<li>`) | `"default"` \| `"success"` \| `"info"` \| `"warning"` \| `"error"` \| `"loading"` | Drives status icon selection and `rich_colors` semantic palette selectors. |
| `[data-expanded]` | `ToastViewport` & `ToastRoot` | `"true"` \| `"false"` | `"true"` when `config.expand` is set or viewport is hovered, focused, or actively swiping. |
| `[data-front]` | `ToastRoot` (`<li>`) | `"true"` \| `"false"` | `"true"` exclusively for `index == 0`; `"false"` for background cards (`index >= 1`). |
| `[data-visible]` | `ToastRoot` (`<li>`) | `"true"` \| `"false"` | `"true"` when `index < visible_toasts` (default `3`); `"false"` for overflow cards (`opacity: 0; pointer-events: none;`). |
| `[data-position]` | `ToastViewport` & `ToastRoot` | `"top-left"` \| `"top-right"` \| `"top-center"` \| `"bottom-left"` \| `"bottom-right"` \| `"bottom-center"` | Combined corner placement hook. |
| `[data-x-position]` | `ToastViewport` & `ToastRoot` | `"left"` \| `"center"` \| `"right"` | Horizontal alignment hook (`left`, `translateX(-50%)`, or `right`). |
| `[data-y-position]` | `ToastViewport` & `ToastRoot` | `"top"` \| `"bottom"` | Vertical anchor and `--lift` sign (`1` for `top`, `-1` for `bottom`). |
| `[data-dismissible]` | `ToastRoot` (`<li>`) | `"true"` \| `"false"` | `"false"` when `dismissible == Some(false)` or `ToastType::Loading` (swipe disabled). |
| `[data-swiping]` / `[data-swiped]` | `ToastRoot` (`<li>`) | `"true"` (present while swiping) | Suppresses CSS `transition` and `user-select` during live pointer drag. |
| `[data-swipe-out]` | `ToastRoot` (`<li>`) | `"true"` \| `"false"` | `"true"` when dismissal was triggered by crossing swipe distance (`45px`) or flick velocity (`0.11 px/ms`). |
| `[data-swipe-direction]` | `ToastRoot` (`<li>`) | `"left"` \| `"right"` \| `"up"` \| `"down"` | Selects directional `@keyframes swipe-out-{left,right,up,down}` animation. |
| `[data-title]`, `[data-description]` | `ToastTitle`, `ToastDescription` | `""` | Typography and muted foreground hooks inside card content. |
| `[data-button]`, `[data-cancel]` | `ToastAction` (`<button>`) | `""` | Primary action button (`[data-button]`) and secondary cancel button (`[data-cancel]`) hooks. |
| `[data-close-button]` | `ToastClose` (`<button>`) | `""` | Corner/inline dismiss button hook (`data-radix-toast-announce-exclude="true"`). |

---

## 3. Part B: Exhaustive `shadcn-dioxus` Output Capability Matrix

The table below defines every styling, composition, theme, icon, and responsive requirement owned by `shadcn-dioxus` (`ah:01M7BTR8FNX62N461B3Q6837YJ`), triangulated against [`sonner.tsx`](../../reference/shadcn-ui/apps/v4/registry/new-york-v4/ui/sonner.tsx), [`toast.tsx`](../../reference/shadcn-ui/apps/v4/registry/bases/base/ui/toast.tsx), [`sonner.md`](../../reference/shadcn-svelte/docs/content/components/sonner.md), and [`styles.css`](../../reference/sonner/src/styles.css).

| Capability Domain | Upstream Reference Ground Truth | `shadcn-dioxus` Implementation Specification | Acceptance Criterion |
|---|---|---|---|
| **Single Drop-In `<Toaster />` & Re-Exports** | `shadcn-ui` (`sonner.tsx`) and `shadcn-svelte` (`sonner.svelte`) expose `<Toaster />` with `class="toaster group"` and re-export `toast`. | `shadcn_dioxus::sonner::Toaster` (re-exported at crate root) composes `monoxus::toast::{ToastProvider, ToastViewport}`, renders custom styled item template (icon slot + `[data-content]` flex column + action/cancel buttons + close button), and re-exports `monoxus::toast::toast` plus `ToastOptions`, `ToastActionData`, `ToastPosition`, `ToastId`. | `AC-1` |
| **shadcn Design Token Variable Mapping** | `sonner.tsx` maps `--normal-bg: var(--popover)`, `--normal-text: var(--popover-foreground)`, `--normal-border: var(--border)`, `--border-radius: var(--radius)`. | `<Toaster />` binds Tailwind v4 / shadcn theme variables (`--popover`, `--popover-foreground`, `--border`, `--radius`, `--muted-foreground`, `--destructive`) with fallback HSL values when host app omits CSS theme variables. | `AC-2`, `AC-6` |
| **Stack Variable Consumption & Resting Transform** | `styles.css` & `toast.tsx` position `[data-sonner-toast]` absolutely inside fixed viewport, deriving `--lift` (`-1` bottom, `1` top) and translating/scaling by `--toasts-before` and `--scale`. | Consumes `--front-toast-height`, `--height`, `--offset`, `--scale`, `--z-index`, `--index`, `--toasts-before`, `--gap`, `--width`, `--swipe-amount-x`, `--swipe-amount-y`, `--offset-*`, and `--mobile-offset-*`. Resting collapsed transform: `translateY(calc(var(--lift) * var(--gap, 14px) * var(--toasts-before, 0))) scale(var(--scale, 1))`. | `AC-2` |
| **Collapsed Stack Height Clamping** | `styles.css:297-317` sets `[data-expanded='false'][data-front='false'] { height: var(--front-toast-height); }` and fades inner children (`> * { opacity: 0; }`). | `[data-sonner-toast][data-expanded="false"][data-front="false"]` enforces `height: var(--front-toast-height); overflow: hidden;` and fades behind-front children (`> *:not([data-close-button]) { opacity: 0; pointer-events: none; }`) so multi-line background toasts never bleed past a shorter front toast (relying on `ToastRoot` emitting zero inline `height:` property). Cards with `[data-visible="false"]` set `opacity: 0; pointer-events: none;`. | `AC-3` |
| **Expanded Stack Layout & `::after` Hover Gap-Bridge** | `styles.css:283-290, 324-327` and `toast.tsx:41` restore card height and attach an invisible `::after` pseudo-element of `height: calc(var(--gap) + 1px)` spanning `width: 100%` across the inter-card gap. | When `[data-expanded="true"]`, cards apply `transform: translateY(calc(var(--lift) * var(--offset))) scale(1)` and `height: var(--height, auto)`. `[data-sonner-toast][data-expanded="true"]::after` renders `content: ""; position: absolute; left: 0; width: 100%; height: calc(var(--gap, 14px) + 1px); pointer-events: auto;` (`bottom: 100%` for `data-y-position="bottom"`, `top: 100%` for `data-y-position="top"`), bridging pointer hit-testing across card gaps so cursor movement never triggers `mouseleave` stack collapse. | `AC-4` |
| **Entrance, Exit (`data-state="closed"`), & Swipe-Out Motion (`200ms`)** | `styles.css:329-428`, `index.tsx:155-158`, & `monoxus::toast::TIME_BEFORE_UNMOUNT` (`200ms`) coordinate `[data-mounted="false" -> "true"]` entrance CSS `transition`, exit transitions, and directional `swipe-out-{left,right,up,down}` keyframes within `200ms`. | Entrance MUST use Sonner's CSS `transition` model (`opacity: 0; --y: translateY(calc(var(--lift) * -100%))` on `[data-mounted="false"]` transitioning to `--y: translateY(0); opacity: 1` on `[data-mounted="true"]`) rather than CSS `@keyframes`, because entrance `@keyframes` conflict with dynamic `--y` / `--scale` / `--offset` / `--swipe-amount-*` `transform` composition (see **Section 4, Note 6** for the `root.rs:441` `next_frame().await` commit check). Non-swipe exit (`[data-state="closed"][data-swipe-out="false"]`) transitions opacity/transform within `200ms`. Swipe dismissal (`[data-swipe-out="true"][data-swipe-direction="left"\|"right"\|"up"\|"down"]`) runs `200ms ease-out forwards` keyframes starting from `var(--swipe-amount-x/y)` so DOM eviction at `TIME_BEFORE_UNMOUNT` (`200ms`) never clips active motion or flashes back to origin. During `[data-swiping="true"]`, `transition: none` applies immediately. | `AC-5` |
| **Theme (`light`/`dark`/`system`), `rich_colors`, & `invert` Variants** | `sonner.tsx`, `sonner.md`, and `styles.css:467-582` support `theme="light"\|"dark"\|"system"`, `richColors` semantic palettes (`success`, `info`, `warning`, `error`), and `invert`. | `<Toaster />` exposes `theme: ToasterTheme` (`Light`, `Dark`, `System` matching `.dark` ancestor or `prefers-color-scheme: dark`), `rich_colors: bool` (`data-rich-colors="true"`), and `invert: bool` (`data-invert="true"`), plus per-part `class` / `toast_options` styling overrides. | `AC-6` |
| **Bundled Status Icons & Close (`X`) Icon Slots** | `sonner.tsx:20-26`, `toast.tsx:142-224`, and `sonner.md:150-164` render `CircleCheckIcon` (`success`), `InfoIcon` (`info`), `TriangleAlertIcon` (`warning`), `OctagonXIcon` (`error`), `Loader2Icon` with `animate-spin` (`loading`), and `XIcon` (`close`), all `size-4` and `aria-hidden="true"`. | Ships inline SVG components matching Lucide geometry (`CircleCheck`, `Info`, `TriangleAlert`, `OctagonX`, `Loader2` with `animate-spin`, and `X`) wrapped in `[data-icon]` / `[data-close-button]` with `aria-hidden="true"`, plus optional `ToasterIcons` prop overrides so callers can substitute custom `Element` icons per state. | `AC-7` |
| **Mobile Viewport (`@media (max-width: 600px)`) & RTL Rules** | `styles.css:430-465` switches viewport to full-width edge-to-edge layout anchored by `--mobile-offset-*` and clears horizontal `center` `translateX(-50%)`. | `@media (max-width: 600px)` sets viewport `left: var(--mobile-offset-left); right: var(--mobile-offset-right); width: auto; transform: none;` and toast cards `left: 0; right: 0; width: 100%;`, with `top`/`bottom` bound to `--mobile-offset-top` / `--mobile-offset-bottom` and logical RTL (`[dir="rtl"]`) button/close alignment. | `AC-8` |
| **Text Wrapping & Blitz Stylo Compatibility** | `styles.css:92, 181-183` sets `overflow-wrap: anywhere` on `[data-sonner-toast]` and `flex: 1; min-width: 0;` on `[data-content]`. | Applies `overflow-wrap: anywhere; box-sizing: border-box;` on `[data-sonner-toast]` and `flex: 1 1 0%; min-width: 0;` on `[data-content]`. Paired with `parley::CHROMIUM_LINE_BREAK_OVERRIDE` (`ah:01M7BTP5AGTS2ACJHZ7V0VAGA2`), long URLs and ASCII tokens wrap identically in Chromium/WebKit and Blitz Native without horizontal card blow-out. Avoids CSS `calc()` sign-inversion hacks (`scale(calc(-1 * ...))` in upstream `styles.css:299`) by consuming pre-computed positive `var(--scale)` from `monoxus::toast`. | `AC-2`, `AC-9` |

---

## 4. Blitz Stylo & Vello Engine Compatibility Notes

To maintain cross-host equivalence between Chromium/WebKit (Dioxus Web) and Stylo/Taffy/Parley/Vello (Dioxus Native):

1. **Positive Pre-Computed `--scale` & `--offset`**: Upstream Sonner's CSS (`styles.css:298-299`) computes negative scale via `scale(calc(-1 * var(--scale)))` due to a historical sign quirk. `monoxus::toast::ToastStackLayout` already publishes positive `0.700..=1.000` `--scale` and pixel `--offset` (`px` units included). `shadcn-dioxus` CSS MUST consume `scale(var(--scale, 1))` directly so Stylo and Chromium produce identical transform matrices.
2. **Generated `::after` Pseudo-Element Hit-Testing**: Blitz Stylo supports `::after` with `position: absolute`, explicit `width: 100%`, and `height: calc(var(--gap, 14px) + 1px)`. Both hosts must verify continuous hover state (`data-expanded="true"`) while moving the pointer across the 14px vertical gap between stacked cards.
3. **Animation & Transition Event Scoping**: `Loader2` uses `animate-spin` inside `[data-icon]` while `[data-sonner-toast]` listens for exit completion. Upstream remediation in `ah:01M7BTQGVJBB13RXAAK9AWGCS8` ensures `ToastRoot`'s `onanimationend` / `ontransitionend` handlers ignore descendant animations (such as spinner rotation or icon fade-in) and only evict when the root `<li>` itself is in `ToastPhase::Dismissing`.
4. **ASCII Punctuation Wrapping (`/` and `|`)**: With `parley::CHROMIUM_LINE_BREAK_OVERRIDE` enabled in `blitz-dom` (`ah:01M7BTP5AGTS2ACJHZ7V0VAGA2`) and `overflow-wrap: anywhere; min-width: 0;` on toast content containers, unbroken paths, URLs, and structured identifiers measure and wrap identically on Web and Blitz Native.
5. **Natural `height: auto` Measurement Without Inner Wrapper (`Document::measure_auto_height`)**: `monoxus::toast::ToastRoot` renders `{children}` directly inside `<li data-sonner-toast>` without any `<div data-toast-inner>` wrapper (preserving child flex/grid selectors) and measures natural unscaled `height: auto` border-box height via `oxidase::dom::Document::measure_auto_height` on mount and `ToastItem.content_generation` updates rather than continuous `ResizeObserver` loops, so CSS clamping (`height: var(--front-toast-height)`) never locks background card `--height` to the front card height.
6. **Recommended Canonical Architecture & Co-Applied Mount Ordering (`ah:01M7BTR8FNX62N461B3Q6837YJ`)**:
   - **Recommended CSS Hybrid (`shadcn-dioxus`)**: Toast entrance is driven via `[data-mounted="false" -> "true"]` CSS `transition` (avoiding CSS `@keyframes` on entrance, which eliminates `--y`, `--scale`, `--offset`, and `--swipe-amount-*` transform composition and fill-mode collisions per upstream `ui/reference/sonner/src/index.tsx:155-158` and `styles.css:81-93, 292-295`), exit is driven via `[data-state="closed"][data-swipe-out="false"]` `200ms` CSS `transition`, and gesture swipe exit is driven via `[data-swipe-out="true"][data-swipe-direction]` `200ms ease-out forwards` `@keyframes`.
   - **Two Engine Root Causes Requiring `next_frame().await` Ordering**:
     1. *Pre-Redraw Poll Coalescing*: In Blitz Native (`blitz/packages/dioxus-native-dom/src/dioxus_document.rs:254-259`, `blitz/packages/blitz-shell/src/application.rs:95-98`, `blitz/packages/blitz-shell/src/window.rs:379-415`), `onmounted` runs inside `doc.poll()`, so synchronous `is_mounted.set(true)` (`../../monoxus/src/toast/components/root.rs:441`) queues another `BlitzShellEvent::Poll` before the first `window.redraw()`, coalescing `data-mounted="false" -> "true"` into a single initial style frame and skipping CSS transitions.
     2. *Frame-1 `transition: none` Cancellation*: In `root.rs:448-453`, re-running `measure_toast_auto_height` after `next_frame().await` *after* `is_mounted.set(true)` triggers Blitz Native's slow-path `Document::measure_auto_height` (`util/oxidase/crates/oxidase/src/dom/native.rs:464-481, 503-525` whenever `height` is clamped e.g. `var(--front-toast-height)`), which temporarily injects `transition: none; height: auto;` and calls `base.resolve(now)`, cancelling Stylo's active entrance transition 1 frame into the animation.
   - **Deferred Co-Application & Live Proof Rule (`ah:01M7BTR8FNX62N461B3Q6837YJ`)**: Rather than building a throwaway CSS harness in headless `monoxus` now, when implementing `ah:01M7BTR8FNX62N461B3Q6837YJ` (alongside migrating [`../Cargo.toml`](../Cargo.toml) onto workspace `monoxus`), reorder [`../../monoxus/src/toast/components/root.rs`](../../monoxus/src/toast/components/root.rs) (`onmounted`) to: (a) run initial `measure_toast_auto_height` while `data-mounted="false"`, (b) `oxidase::frame::next_frame().await` so Frame 0 commits `data-mounted="false"`, and (c) call `is_mounted.set(true)` without a post-flip `transition: none` re-measurement pass (updating [`../../monoxus/tests/native_data_gesture_test.rs`](../../monoxus/tests/native_data_gesture_test.rs) `L1568-1572` by 1 frame), and prove mid-transition interpolation live on Web (`ego-browser`) and Native (`blitz-host`) under `AC-9`.
7. **Zero-Height `<ol data-sonner-toaster>` Focus-Ring Prohibition & `outline-offset` Caveat**: `<ol data-sonner-toaster>` (`tabindex="-1"`, `role="region"`) has `0px` intrinsic layout height because all `<li data-sonner-toast>` cards are `position: absolute`. Applying `:focus-visible { outline: ... }` on `[data-sonner-toaster]` renders a detached collapsed horizontal bar (`0px` height in Blitz, `2px * outline-offset` hollow slit in Web; see `techton7/blitz#12` / `DioxusLabs/blitz#1225`). `shadcn-dioxus` MUST set `[data-sonner-toaster], [data-sonner-toaster]:focus, [data-sonner-toaster]:focus-visible { outline: none; }` and place keyboard `:focus-visible` rings exclusively on `[data-sonner-toast]:focus-visible` and action/close `<button>` elements (preferring `box-shadow` ring tokens until `techton7/blitz#12` lands).

---

## 5. Part C: Dual-Host Parity Proof Strategy (`AC-9`)

Closure of `ah:01M7BTR8FNX62N461B3Q6837YJ` requires empirical runtime evidence across all three verification lanes — static/synthetic Rect literals or single-host checks are insufficient per `AGENTS.md`:

### 5.1 Web Live Runtime Proof (`ego-browser` against `dx serve`)
- Serve `shadcn-dioxus` playground (`dx serve --example playground --web --open false --port 8081`).
- Using `ego-browser` (with `wait(...)` strictly in seconds, e.g. `wait(0.3)`):
  1. Dispatch 4 typed toasts (`success`, `info`, `warning`, `error` with multi-line description) and measure live `getBoundingClientRect()` and `getComputedStyle()` on `[data-sonner-toaster]` and `[data-sonner-toast]`:
     - Confirm mid-transition intermediate `opacity` (`< 1`) and `transform` (~`50–100ms` post-dispatch) proving non-coalesced `[data-mounted="false" -> "true"]` entrance CSS `transition` interpolation (`AC-5`).
     - Confirm `--front-toast-height` > `0px`, collapsed background card `height` matches front toast height (`overflow: hidden`), `index == 3` has `data-visible="false"` and `opacity == "0"`, and status SVGs render with `aria-hidden="true"`.
  2. Hover front toast -> verify `data-expanded="true"` and cumulative non-overlapping vertical `top`/`bottom` rects separated by `14px` (`--gap`). Move pointer slowly across the `14px` gap between card 0 and card 1 -> confirm `data-expanded` stays `"true"` throughout (`::after` gap-bridge proof).
  3. With `>= 2` stacked toasts, pointer-click `[data-close-button]` -> confirm zero collapsed focus ring on `<ol data-sonner-toaster>`, confirm stack returns to `data-expanded="false"` on `mouseleave`, and confirm remaining toast countdown timers expire on schedule (`ah:01M7D01CYYPNW2CK0YQYBMNZ53`, `ah:01M7CMFHW4V2V3X375AFM0PQKZ`).
  4. Press `F8` -> verify `document.activeElement` moves to the toaster landmark (`role="region"`). Tab to action/close button and press `Escape` -> verify targeted toast dismisses and focus restores cleanly.
  5. Drag card past `45px` threshold in allowed direction -> verify `data-swipe-out="true"`, `data-swipe-direction`, smooth `200ms` exit animation, and DOM removal after `TIME_BEFORE_UNMOUNT`.
  6. Test `theme="dark"`, `rich_colors=true`, `invert=true`, and mobile viewport (`<= 600px`) computed styles and full-width rects.

### 5.2 Blitz Native Live Runtime Proof (`blitz-host` UDS RPC)
- Launch `cargo run --manifest-path shadcn-dioxus/Cargo.toml --features native --example playground` and attach via `blitz-host`:
  1. Inspect `[data-sonner-toaster]` and `li[data-sonner-toast]` live entrance transition (`[data-mounted="false" -> "true"]` intermediate motion) and live layout bounds (`[x, y, width, height]`) in collapsed stack (confirming clamped height and scaled stack bounds) and expanded stack on pointer hover.
  2. Move pointer across the inter-card `14px` vertical gap via `blitz-host` pointer commands and confirm `data-expanded="true"` remains uninterrupted.
  3. With `>= 2` stacked toasts, pointer-click `[data-close-button]` -> confirm `<ol data-sonner-toaster>` stays unfocused (`outline: none`), `mouseleave` collapses `data-expanded` back to `"false"`, and remaining timers auto-expire.
  4. Verify `F8` landmark focus (`focused: true`), `Escape` dismissal, and out-of-bounds pointer swipe-to-dismiss (`delta_x >= 45px`) with zero post-unmount crashes.

### 5.3 Automated Cross-Host Visual Parity (`dioxus-gui-test --mode parity`)
- Add `toaster-variants` scenario manifest under `shadcn-dioxus/tests/gui/` (alongside [`../tests/gui/gui.toml`](../tests/gui/gui.toml)) covering resting stack, expanded stack, status icon variants (`success`, `info`, `warning`, `error`, `loading`), `rich_colors`, and dark theme states.
- Execute cross-host visual comparison:

```bash
dioxus-gui-test test \
  --suite shadcn-dioxus/tests/gui \
  --package shadcn-dioxus \
  --scenario toaster-variants \
  --mode parity \
  --host-mode supervised
```

- Inspect generated run artifacts (`actual/shadcn-dioxus/toaster-variants/.../{web,native}/desktop/*.png`, `diff/parity/...`, `metadata/run_result.json`, and `report/index.html`) to confirm cross-host visual parity.
