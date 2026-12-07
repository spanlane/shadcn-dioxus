# Wave S2 Exhaustive Feature Ledger: `/` Home Showcase (`CardsDemo`) & `/examples/*` Alignment (`ui/shadcn-dioxus/crates/registry/`, `ui/shadcn-dioxus/site/`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/site_wave_s2_home_examples_ledger.md`  
**Workstream**: `shadcn-dioxus/site` Layout Alignment to `ui.shadcn.com` & `shadcn-svelte` (Wave S2 of S0–S4)  
**Truth State**: `[runtime-proven]` (Verified 2026-12-04: Track P5 `crates/registry` `scroll_area` 5/5 + `select` 10/10 pass; `site` host tests 20/20 pass with 0 warnings; `site` WASM `cargo check --target wasm32-unknown-unknown --features web` pass with 0 errors/0 warnings; `site/worker` 35/35 pass; live `ego-browser` proofs on `http://127.0.0.1:8085` across `1920×1080`, `1440×900`, `1280×800`, and `390×844` confirming `/` Home hero `35px` `.style-luma` CTA, 0 `PageNav`/`ThemeSelector` on `/`, 5/4/3/1 responsive `CardsDemo` columns with 0 horizontal overflow, `.theme-neutral` vars, all 4 overlays (`AlertDialog`, `UIElements` `DropdownMenu`, `PayoutThreshold` `Select` `"USD — United States Dollar"` -> `"EUR — Euro"`, `Payments` `DropdownMenu`) portaling into `#cards-demo-portal.style-rhea.theme-neutral`, `MessageScrollerDemo` streaming `113 -> 468` chars + Reset to `Empty`; `/examples` & `/examples/dashboard` `PageNav` + Track P5 horizontal `ScrollArea` (`overflowX: scroll`) + 6 `ExamplesNav` tabs (`RTL` blue dot), 24-theme `ThemeSelector` (popup outside `#examples-theme-portal`), `Rose` switch updating `.theme-container` + `#examples-theme-portal` `--primary` (`oklch(0.455 0.188 13.697)`) without leaking onto `SiteHeader` + reload persistence + cleanup on `/`, non-fixed embedded `Sidebar` (`position: static`) inside frame, `AreaChart` `ToggleGroup` `13 -> 7` ticks, right `Drawer` (`384×900`) inside `#examples-theme-portal`; `/examples/authentication` frameless split + `Login` toggle + `Spinner` submit/reset; `/examples/{tasks,playground}` 0px inner border + `/examples/rtl` `0px` borderless `has-[[data-slot=rtl-components]]`; `390×844` mobile visible `PageNav` + 0 horizontal overflow; 0 console/page errors; read-only conformance audit `s2-final-audit` PASS with `0 Critical / 0 Major / 3 Minor`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui` (`4057453`, `#12957`): `apps/v4/app/(app)/(root)/page.tsx`, `apps/v4/app/(app)/(root)/components/cards/*`, `apps/v4/examples/radix/message-scroller-demo.tsx`, `apps/v4/components/{page-header,page-nav,examples-nav,theme-selector,active-theme}.tsx`, `apps/v4/app/(app)/examples/{layout.tsx,dashboard/*,authentication/*}`, `apps/v4/registry/new-york-v4/ui/scroll-area.tsx`
- `ui/reference/shadcn-svelte` (`7da90a3`, `#2995`): `docs/src/routes/(app)/(layout)/(root)/+page.svelte`, `docs/src/routes/(app)/(layout)/(root)/components/cards/*`, `docs/src/routes/(app)/(layout)/examples/+layout.svelte`, `docs/src/lib/components/{examples-nav,active-theme,theme-selector}.svelte`, `docs/src/lib/registry/ui/scroll-area/scroll-area.svelte`, `docs/src/app.css`
- Local Substrates: `ui/shadcn-dioxus/crates/registry/src/ui/{scroll_area,select,sidebar,chart,table,drawer,toggle_group,field,spinner,message_scroller,message,bubble,empty,input_group,alert_dialog,dropdown_menu,breadcrumb,item,card,progress,badge,button,checkbox,radio_group,switch,separator,tooltip}.rs`, `ui/shadcn-dioxus/crates/schema/src/themes.rs`, `ui/monoxus/src/{foundation/config.rs,scroll_area/,select/}`, `ui/shadcn-dioxus/site/{assets/input.css,src/**}`

---

## 1. Locked Decisions & Explicit Divergences

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **S2-DEC-01** | Track P5 Registry Wrapper Fixes (`ScrollArea` orientation & `SelectItemData` re-export) | `svelte/.../ui/scroll-area/scroll-area.svelte:6-43`, `monoxus/src/scroll_area/components/{viewport.rs:61-76,scrollbar.rs:69,184-194}`, `ui-sdk/src/foundation/shared.rs:264-269`, `crates/registry/src/ui/{scroll_area.rs:22-78,select.rs:9,120}` | (a) In `crates/registry/src/ui/scroll_area.rs`, add `#[props(default = ScrollAreaOrientation::Vertical)] pub orientation: ScrollAreaOrientation` (explicit default required because `Orientation::default()` is `Horizontal`), `scrollbar_x_class: Option<String>`, and `scrollbar_y_class: Option<String>`. Mount 1 or 2 `ScrollBar` siblings (`Vertical` / `Horizontal`) via `scroll_area_axes(orientation)` (never pass `Orientation::Both` to a single `ScrollBar`, since `monoxus` collapses `Both` to vertical). Existing `ScrollArea {}` callers remain 100% backward compatible. (b) In `crates/registry/src/ui/select.rs:9`, change private `use monoxus::select::SelectItemData;` to `pub use monoxus::select::SelectItemData;` matching public `SelectProps::items: Option<Vec<SelectItemData>>`. Zero `monoxus`/`ui-sdk` runtime changes needed. |
| **S2-DEC-02** | `ActiveTheme`, `ThemeSelector`, `.theme-neutral` CSS & `DesignSystemProvider` Coexistence | `svelte/docs/src/lib/components/{active-theme,theme-selector}.svelte`, `svelte/docs/src/app.css:173-240`, `crates/schema/src/themes.rs:68-73,338`, `site/src/components/page_head.rs:15-16,49-55`, `site/assets/input.css:2-9,307,894-896` | Add unlayered `.theme-neutral` and `.dark .theme-neutral` immediately after `.dark` in `site/assets/input.css` (matching `svelte/docs/src/app.css:173-240`). Move `style-luma.css` after `style-sera.css` (before `style-rhea.css`) in `site/assets/input.css:2-9` so `.style-luma` hero CTAs beat `sera`. Provide `ActiveThemeContext(pub Signal<Option<String>>)` in `site/src/main.rs` (`None` -> `"neutral"` on SSR & WASM frame 0; post-hydration `use_effect` restores `localStorage["shadcn-dioxus-active-theme"]`). Implement `ActiveTheme` returning `VNode::empty()` (avoiding non-reactive `document::Style` hydration skew in `dioxus 0.8.0-alpha.4`), upserting `<style id="shadcn-active-theme">` in `document.head()` on `wasm32` from `shadcn_dioxus_schema::find_theme` / `THEME_DEFS` (24 OKLCH themes SSoT, emitting `.theme-container` & `.dark .theme-container`), and removing `#shadcn-active-theme` in `use_drop`. Implement `ThemeSelector` (`site/src/components/theme_selector.rs`) in `shadcn-svelte` style (`SelectTriggerSize::Sm`, `Theme: {label}`, 24 themes from `all_themes()`, `SelectContent { align: SelectAlign::End, position: SelectPosition::Popper, class: "max-h-80" }`). |
| **S2-DEC-03** | Scoped `PortalHost` via `monoxus::MonoxusConfig` (Zero Clipping & Zero Z-Index Inversion) | `monoxus/src/foundation/config.rs:49-109`, `monoxus/src/foundation/overlay/floating.rs:211-213`, `crates/registry/src/ui/{alert_dialog,dropdown_menu,select}.rs`, `svelte/.../cards/cards-demo.svelte:84-123` | Reject `portal_disabled: true` (traps inline `z-50` overlays inside `CardsDemo`'s `relative z-10` grid beneath `z-20` bottom fade & `SiteHeader` `z-50`, and triggers premature flip/shift against `overflow-hidden`) and reject unscoped `[data-monoxus-floating-content-wrapper]` styling (leaks theme onto `ThemeSelector` & `CommandMenu`). Instead: (a) on `/`, render `<div id="cards-demo-portal" class="style-rhea theme-neutral" />` as a sibling *after* `div.container-wrapper` and wrap `CardsDemo` in `monoxus::MonoxusConfig { default_portal_to: Some(PortalHost::named("cards-demo-portal")), .. }`; (b) on `/examples`, render `<div id="examples-theme-portal" class="theme-container" />` outside `overflow-hidden` and wrap the showcase card body in `MonoxusConfig { default_portal_to: Some(PortalHost::named("examples-theme-portal")), .. }`, keeping `ThemeSelector` outside `MonoxusConfig`. |
| **S2-DEC-04** | `/` Home Hero & 5-Column 16-Card `CardsDemo` Bento (`CardsSkeletonRails` & `TransferFunds` Deferred) | `v4/app/(app)/(root)/page.tsx:72-120`, `v4/app/(app)/(root)/components/cards/index.tsx:82-120`, `svelte/.../(root)/+page.svelte:23-64`, `site/src/components/page_header.rs:9-135` | Replace placeholder `Home` with `<PageHeader class="md:**:[.container]:pb-8 lg:**:[.container]:pb-12">` (`Announcement`, `PageHeaderHeading`, `PageHeaderDescription`, `PageActions class="style-luma"` with SPA `Link` buttons `Get Started` `h-[35px]` -> `/docs/installation` and `View Components` `Secondary` -> `/docs/components`) + full-bleed `container-wrapper flex-1 p-0` > `container overflow-hidden md:px-0 lg:max-w-none` > `.style-rhea.theme-neutral` > 5-column 16-active-card `CardsDemo` (`md:grid-cols-2`, `lg:grid-cols-3`, `min-[1400px]:grid-cols-4!`, `min-[1900px]:grid-cols-5!`, top/bottom edge fades). No `PageNav`/`ExamplesNav`/`ThemeSelector` on `/`. Wrap `CardsSidebarNav`'s 2x2 grid in a single `SidebarProvider { class: "min-h-0" }` (avoids 4x global `Cmd+B` listeners). Explicitly Defer 15-card `min-[2200px]:block` decorative `CardsSkeletonRails` and dormant commented-out `TransferFunds`. |
| **S2-DEC-05** | `MessageScrollerDemo` Pure-Rust WASM Streaming | `v4/examples/radix/message-scroller-demo.tsx`, `svelte/.../examples/message-scroller-demo.svelte`, `site/src/components/copy_button.rs:49-76`, `site/Cargo.toml:28-56` | Implement exact 4 scripted Q&A turns (`1000ms` submitted delay -> `20ms` word+whitespace `\S+\s*` streaming chunks) using existing `wasm-bindgen` + `web-sys` `Window::set_timeout_with_callback_and_timeout_and_arguments_0` (zero new crate dependencies; generation-counter cancellation on Reset/unmount; SSR-safe no-op). Exercises `Empty` -> `MessageScroller` (`auto_scroll: None`) + `MessageScrollerItem { scroll_anchor }` + `MessageScrollerButton` + `Tooltip` + `DropdownMenu`. |
| **S2-DEC-06** | Mobile `<md` Live Responsive Rendering (Explicit Divergence from Static PNGs) | `v4/app/(app)/(root)/page.tsx:96-113`, `v4/app/(app)/examples/layout.tsx:67`, `svelte/.../examples/+layout.svelte:41` | `site/assets/` has no static PNG screenshots (`full-light.png`, `full-dark.png`, `/examples/*-{light,dark}.png`). Keep `CardsDemo` (1-col responsive on `<md`), `PageNav` (`class: "flex"`), and all 5 example apps live and responsive at `<md` instead of hiding them behind broken/missing image assets. |
| **S2-DEC-07** | `/examples` Shell, `ExamplesNav`, `/examples/dashboard` v4 & `/examples/authentication` v4 | `v4/app/(app)/examples/{layout.tsx,dashboard/*,authentication/*}`, `v4/components/examples-nav.tsx`, `crates/registry/src/blocks/dashboard_01.rs`, `crates/registry/src/ui/{sidebar.rs:540-650,chart.rs:2290-2312,toggle_group.rs:60}` | Extract `site/src/components/examples_nav.rs` using post-Track P5 `ScrollArea { orientation: ScrollAreaOrientation::Both, scrollbar_x_class: "invisible" }`, leading `"Examples" -> /` + 5 tabs (`Dashboard` active on `/examples` & `/examples/dashboard`, `Tasks`, `Playground`, `Authentication`, `RTL` with `size-2 rounded-full bg-blue-500` dot). Align `site/src/pages/examples.rs` to `ActiveTheme {}` + `PageHeader` + `PageNav` (`ExamplesNav` + `ThemeSelector`) + `.section-soft` > `.theme-container` > bordered card frame (`has-[[data-slot=rtl-components]]` override) + trailing `{()}` hydration anchor; keep `/examples` rendering Dashboard directly. Upgrade `/examples/dashboard` to v4 (`SidebarProvider` + `Sidebar { collapsible: SidebarCollapsible::None, class: "hidden h-auto shrink-0 border-r md:flex" }` + `SidebarInset { class: "min-w-0" }` + `SiteHeader` + 4 `@container/card` `SectionCards` + `ChartAreaInteractive` sampled 90d/30d/7d stacked `AreaChart` w/ `ToggleGroup { spacing: 0 }` & `Select` + interactive v4 `Table` w/ 4 tabs, column visibility `DropdownMenuCheckboxItem`, row selection `Checkbox`, inline Target/Limit `Input`s, Reviewer `Select`, pagination w/ Rows-per-page `Select`, single controlled right `Drawer` detail viewer; DnD row reorder Deferred). Upgrade `/examples/authentication` to v4 frameless 2-col split (`bg-primary/5` left panel + top-right `Login`/`Create account` toggle + frameless `sm:w-[350px]` `FieldGroup`/`FieldSeparator`/`Spinner`/`FieldDescription` form). |
| **S2-DEC-08** | `tasks`, `playground`, `rtl` Frame Compatibility (Option A Scope) | `site/src/examples/{tasks.rs:237,playground.rs:84,rtl.rs:28-31}` | Strip redundant outer `rounded-xl border border-border bg-background shadow-xs` wrappers from `tasks.rs`, `playground.rs`, and `rtl.rs` so they sit cleanly inside the `/examples` bordered card frame with zero double-borders. Add `data-slot="rtl-components"` on `rtl.rs` root so the shell's `has-[[data-slot=rtl-components]]` borderless frame rule activates cleanly. Full v4 rewrites of `tasks`, `playground`, and 16-card `rtl` are explicitly Deferred in Option A. |

---

## 2. Bounded Work Slices & Owned Files

### Track P5 — Registry Wrapper Fixes (`s2-p5-registry`)
**Owned Files**:
- `ui/shadcn-dioxus/crates/registry/src/ui/scroll_area.rs`
- `ui/shadcn-dioxus/crates/registry/src/ui/select.rs`

**Exact Requirements**:
1. `scroll_area.rs`:
   - Add `#[props(default = ScrollAreaOrientation::Vertical)] pub orientation: ScrollAreaOrientation`, `#[props(default, into)] pub scrollbar_x_class: Option<String>`, and `#[props(default, into)] pub scrollbar_y_class: Option<String>` to `ScrollAreaProps`.
   - Add `fn scroll_area_axes(orientation: ScrollAreaOrientation) -> (bool, bool)` (`Vertical => (true, false)`, `Horizontal => (false, true)`, `Both => (true, true)`).
   - Replace hardcoded `ScrollBar {}` with conditional vertical and horizontal `ScrollBar` siblings forwarding `scrollbar_y_class` and `scrollbar_x_class`.
   - Add unit tests: `scroll_area_axes_mapping`, `scroll_area_orientation_sets_expected_monoxus_scrollbar_flags` (probe `monoxus::scroll_area::ScrollAreaContext` for default `Vertical`, `Horizontal`, `Both`, plus class forwarding), and horizontal `ScrollBar` `data-orientation="horizontal"`.
2. `select.rs`:
   - Change line 9 from `use monoxus::select::SelectItemData;` to `pub use monoxus::select::SelectItemData;` (verify re-export via `crates/registry/src/ui/mod.rs` / `lib.rs` glob export).

---

### Slice S2.1 — Theme CSS, `ActiveTheme`, `ThemeSelector` & `ExamplesNav` (`s2-1-theme-css`)
**Owned Files**:
- `ui/shadcn-dioxus/site/assets/input.css`
- `ui/shadcn-dioxus/site/src/components/active_theme.rs` (new)
- `ui/shadcn-dioxus/site/src/components/theme_selector.rs` (new)
- `ui/shadcn-dioxus/site/src/components/examples_nav.rs` (new)
- `ui/shadcn-dioxus/site/src/main.rs`

**Exact Requirements**:
1. `site/assets/input.css`:
   - Reorder `style-luma.css` after `style-sera.css` (before `style-rhea.css`) in `@import` lines 2–9.
   - Add unlayered `.theme-neutral { ... }` and `.dark .theme-neutral { ... }` immediately after `.dark { ... }` (line 307), matching `reference/shadcn-svelte/docs/src/app.css:173-240`.
2. `site/src/components/active_theme.rs`:
   - `ActiveThemeContext(pub Signal<Option<String>>)` with `current()`, `set(name)`, `build_theme_container_css(name) -> String` (pure helper testable on host: looks up `shadcn_dioxus_schema::find_theme(name)`, emits `.theme-container { --k: v; ... }\n.dark .theme-container { --k: v; ... }` prefixing `--` to keys; returns `""` for `"neutral"` or unknown).
   - `ActiveThemeProvider` (or context init in `site/src/main.rs` `App`): initializes `Signal<Option<String>>` to `None` on SSR & WASM frame 0, post-hydration `use_effect` loads `localStorage["shadcn-dioxus-active-theme"]`, persists updates to `localStorage`.
   - `ActiveTheme` component: returns `VNode::empty()`, on `wasm32` upserts `<style id="shadcn-active-theme">` in `document.head()` whenever active theme changes, and removes `#shadcn-active-theme` in `use_drop`.
   - Unit tests for `build_theme_container_css` (neutral empty, blue/rose emit light + dark `.theme-container` rules with `--` prefix).
3. `site/src/components/theme_selector.rs`:
   - `ThemeSelector { class: Option<String> }` using `Label { r#for: "theme-selector", class: "sr-only", "Theme" }`, controlled `Select` over all 24 `shadcn_dioxus_schema::all_themes()` (sorted alphabetically, passing `items: Some(Vec<SelectItemData>)`), `SelectTrigger { id: "theme-selector", size: SelectTriggerSize::Sm, class: "justify-start border-secondary bg-secondary text-secondary-foreground shadow-none" }` with `SelectValue { "Theme: {label}" }`, `SelectContent { align: SelectAlign::End, position: SelectPosition::Popper, class: "max-h-80" }`, `SelectItem { class: "data-selected:opacity-50" }`.
4. `site/src/components/examples_nav.rs`:
   - `ExamplesNav { class: Option<String> }` reading active route via `use_route::<Route>()`.
   - Uses post-Track P5 `ScrollArea { class: "max-w-[96%] md:max-w-[600px] lg:max-w-none", orientation: ScrollAreaOrientation::Both, scrollbar_x_class: "invisible" }`.
   - 6 `Link` items: `Examples` (`Route::Home {}`), `Dashboard` (`Route::ExamplePage { slug: "dashboard" }`, active on `/examples` AND `/examples/dashboard`), `Tasks`, `Playground`, `Authentication`, `RTL` (with `<span class="flex size-2 rounded-full bg-blue-500" title="New" />`).
5. `site/src/main.rs`:
   - Provide `ActiveThemeContext` inside `App`.

---

### Slice S2.2 — `CardsDemo` Chat & Interactive Primitives (`s2-2-cards-chat-ui`)
**Owned Files**:
- `ui/shadcn-dioxus/site/src/components/cards/message_scroller_demo.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/ui_elements.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/sidebar_nav.rs` (new)

**Exact Requirements**:
1. `message_scroller_demo.rs`: `MessageScrollerDemo` implementing all 4 scripted turns (`1000ms` delay -> `20ms` `\S+\s*` word-chunk streaming via `web_sys::Window::set_timeout_with_callback_and_timeout_and_arguments_0` + generation counter cancellation), `Empty` initial state, `MessageScroller` + `MessageScrollerItem { message_id, scroll_anchor }` + `MessageScrollerButton`, Reset button with `Tooltip`, attachment `DropdownMenu` (`side: Some(DropdownMenuSide::Top)`, `align: DropdownMenuAlign::Start`), Send `InputGroupButton`. Unit test for chunk splitter `\S+\s*`.
2. `ui_elements.rs`: `UIElements` matching upstream (`Button`s w/ `ArrowRight`, `InputGroup` w/ `Search`, `Textarea`, `Badge`s incl. `hidden 4xl:flex`, `RadioGroup`, `Checkbox` using `CheckedState::Checked`, `Switch`, `AlertDialog` w/ `AlertDialogSize::Sm`, `ButtonGroup` + `DropdownMenu` w/ `DropdownMenuItemVariant::Destructive`). No `portal_disabled: true` (scoped via `MonoxusConfig` in `Home`).
3. `sidebar_nav.rs`: `CardsSidebarNav` (distinct name to avoid colliding with `components::SidebarNav`) wrapping 4 `SidebarSection` cards (`Overview`, `Planning`, `Support`, `Account`) in a single `SidebarProvider { class: "min-h-0" }`, each with `Sidebar { collapsible: SidebarCollapsible::None, class: "w-full bg-transparent" }`, verified Lucide icon names (`ChartPie`, `CircleQuestionMark`, etc.).

---

### Slice S2.3 — `CardsDemo` Forms & Navigation Cards (`s2-3-cards-forms-nav`)
**Owned Files**:
- `ui/shadcn-dioxus/site/src/components/cards/payout_threshold.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/account_access.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/payments.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/new_milestone.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/notification_settings.rs` (new)

**Exact Requirements**:
1. `payout_threshold.rs`: `PayoutThreshold` with `CardAction` dismiss `X`, `Select` using `items: Some(Vec<SelectItemData>)` + `default_value: "usd"` + `SelectContent { position: SelectPosition::Popper, same_width: true }`, `Progress { value: Some(25.0) }`, `Textarea`.
2. `account_access.rs`: `AccountAccess` with email/password `Field`s, `Button`, `Item { variant: ItemVariant::Muted, child: Callback }` rendering `<a>` with inner `ItemMedia`/`ItemContent`/`ArrowRight` inside `child`.
3. `payments.rs`: `Payments` with `Breadcrumb*` + inline `DropdownMenu` (`Ellipsis` icon, `Profile`/`Statements`/`Documents`) + `ItemGroup` of muted `<a>` `Item`s.
4. `new_milestone.rs`: `NewMilestone` with editable signal-backed `Input`s (`goal-name`, `target-amount` = `"$15,000"`, `target-date` = `"Dec 2025"`) + `Create Goal` / `Cancel` buttons.
5. `notification_settings.rs`: `NotificationSettings` with 4 interactive `Field { orientation: FieldOrientation::Horizontal, has_content: true }` + `Checkbox` (`transactions`/`security` `Checked`, `goals`/`market` `Unchecked`).

---

### Slice S2.4 — `CardsDemo` Data & Visual Cards (`s2-4-cards-data-viz`)
**Owned Files**:
- `ui/shadcn-dioxus/site/src/components/cards/qr_connect.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/analytics_card.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/contribution_history.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/dividend_income.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/power_usage.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/savings_targets.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/claimable_balance.rs` (new)
- `ui/shadcn-dioxus/site/src/components/cards/empty_distribute_track.rs` (new)

**Exact Requirements**:
1. `qr_connect.rs`: `QrConnect` with exact 21×21 binary matrix SVG (`view_box: "0 0 21 21"`, `shape_rendering: "crispEdges"`).
2. `analytics_card.rs`: `AnalyticsCard` with `Card { size: CardSize::Sm, class: "mx-auto w-full max-w-sm data-[size=sm]:pb-0" }`, `Badge { "+10%" }`, `Button { Outline, Sm }`, inline SVG area+stroke sparkline (`text-chart-1`).
3. `contribution_history.rs`: `ContributionHistory` with 5-bar CSS flex chart (`bg-chart-1..5`), 2 muted `Item`s, `View Full Report` button.
4. `dividend_income.rs`: `DividendIncome` with 4 holdings + 4-bar mini `bg-chart-2` histograms + `CardAction` dismiss `X`.
5. `power_usage.rs`: `PowerUsage` with 8 hourly CSS flex bars (`6a..8p`, `bg-chart-2`), `Separator`, 2-col KPI (`3.4 kW`, `+1.2 kW`).
6. `savings_targets.rs`: `SavingsTargets` with 2 muted `Item`s + `Progress { value: Some(65.0) }` & `Progress { value: Some(32.0) }`.
7. `claimable_balance.rs`: `ClaimableBalance` with `$` currency formatting (`$1,211.29`, `$1,248.75`, `-$37.46`, `$1,211.29 USD`), `Badge { Outline }` with yellow dot `Pending Setup`, `Separator`.
8. `empty_distribute_track.rs`: `EmptyDistributeTrack` with `Empty` + `EmptyMedia { Icon, Plus }` + `Distribute Track` + `Create Release` button.

---

### Slice S2.5 — `/examples/dashboard` v4 Upgrade (`s2-5-examples-dash`)
**Owned Files**:
- `ui/shadcn-dioxus/site/src/examples/dashboard.rs`

**Exact Requirements**:
- Replace legacy v3 dashboard with v4 architecture (`SidebarProvider` + `Sidebar { collapsible: SidebarCollapsible::None, class: "hidden h-auto shrink-0 border-r md:flex" }` + `SidebarInset { class: "min-w-0" }`):
  - `AppSidebar`: `SidebarHeader` (`Acme Inc.`), `NavMain`, `NavDocuments` (hover `SidebarMenuAction` + `DropdownMenu`), `NavSecondary` (`mt-auto`), `NavUser` (`Avatar` + `DropdownMenu`).
  - `SiteHeader`: sticky `h-(--header-height) border-b bg-background/90` with active view title + `Quick Create` button.
  - `SectionCards`: 4 `@container/card` KPI cards (`Total Revenue`, `New Customers`, `Active Accounts`, `Growth Rate`) with trend `Badge`s and `@5xl/main:grid-cols-4`.
  - `ChartAreaInteractive`: `ToggleGroup { spacing: 0, r#type: ToggleGroupMode::Single, variant: Some(ToggleVariant::Outline) }` + mobile `Select` (explicit `SelectValue` label children) switching `90d` (12–14 sampled pts), `30d` (10 pts), `7d` (7 daily pts) rendered via `AreaChart` with explicit `series: vec!["mobile", "desktop"]`, `stacked: true`, `smooth: true`, `show_y_axis: false`, `fill_opacity: 0.35`, `var(--chart-1)` & `var(--chart-2)`.
  - Interactive v4 `Table`: 4 `Tabs` (`Outline`, `Past Performance` [3], `Key Personnel` [2], `Focus Documents`) + mobile `Select`, column visibility `DropdownMenuCheckboxItem` (`close_on_select: false`), 20+ rows, header/row `Checkbox` selection (`CheckedState::Indeterminate`), inline editable Target/Limit `Input`s, inline Reviewer `Select`, row actions `DropdownMenu`, pagination bar (`Rows per page` `Select` `side: Top`, `Page X of Y`, 4 nav buttons), single controlled `Drawer { direction: DrawerDirection::Right }` opened on Header link click or Edit action showing 6-month `AreaChart` + editable fields. DnD row reorder omitted (Deferred).

---

### Slice S2.6 — `/examples/authentication` v4 Upgrade & `tasks`/`playground`/`rtl` Frame Compatibility (`s2-6-examples-auth-compat`)
**Owned Files**:
- `ui/shadcn-dioxus/site/src/examples/authentication.rs`
- `ui/shadcn-dioxus/site/src/examples/tasks.rs`
- `ui/shadcn-dioxus/site/src/examples/playground.rs`
- `ui/shadcn-dioxus/site/src/examples/rtl.rs`

**Exact Requirements**:
1. `authentication.rs`: Frameless 2-col split (`lg:grid-cols-2`, no outer `Card` border): top-right ghost toggle (`Login` / `Create account`), left panel (`bg-primary/5 text-primary dark:border-r`, Acme Inc + Sofia Davis quote), right `sm:w-[350px]` stack (`FieldGroup`, email `Input`, submit `Button` with `Spinner` loading state reset via `web_sys` timeout, `FieldSeparator { "Or continue with" }`, outline `GitHub` button with `GithubIcon`/`Spinner`, `FieldDescription` ToS/Privacy links with `prevent_default`).
2. `tasks.rs`: Strip outer `rounded-xl border border-border bg-background shadow-xs` -> `"flex h-full flex-1 flex-col gap-6 p-4 sm:p-6 md:p-8"`.
3. `playground.rs`: Strip outer `rounded-xl border border-border bg-background shadow-xs` -> `"flex flex-1 flex-col space-y-6 p-4 sm:p-6"`.
4. `rtl.rs`: Add `"data-slot": "rtl-components"` and replace outer bordered card class with `"space-y-6 p-1 sm:p-2"` so the `/examples` shell's `has-[[data-slot=rtl-components]]` rule removes the outer border/bg cleanly.

---

### Slice S2.7 — `CardsDemo` Grid, `components/mod.rs`, `Home` & `/examples` Shell Wiring (`s2-7-home-shell-wire`, Sequential after S2.1–S2.6)
**Owned Files**:
- `ui/shadcn-dioxus/site/src/components/cards/mod.rs` (new)
- `ui/shadcn-dioxus/site/src/components/mod.rs`
- `ui/shadcn-dioxus/site/src/pages/home.rs`
- `ui/shadcn-dioxus/site/src/pages/examples.rs`

**Exact Requirements**:
1. `cards/mod.rs`: Export all 16 card modules and assemble `CardsDemo` (`[data-slot="demo"]`, 5-column responsive grid, top/bottom gradient edge fades, `MessageScrollerDemo` caption-hiding wrapper `**:[.text-center.text-xs]:hidden`, 1-col responsive on `<md`).
2. `components/mod.rs`: Export `active_theme`, `theme_selector`, `examples_nav`, `cards` (`CardsDemo`).
3. `pages/home.rs`: `PageHeader` (`class: "md:**:[.container]:pb-8 lg:**:[.container]:pb-12"`) + `Announcement` + `PageHeaderHeading` + `PageHeaderDescription` + `PageActions { class: "style-luma" }` (`Get Started` `h-[35px]` -> `Route::DocPageView { slug: "installation" }`, `View Components` `Secondary` -> `Route::ComponentsIndex {}`) + `div.container-wrapper.flex-1.p-0` > `div.container.overflow-hidden.md:px-0.lg:max-w-none` > `div.style-rhea.theme-neutral` > `MonoxusConfig { default_portal_to: Some(PortalHost::named("cards-demo-portal")), CardsDemo {} }` + sibling `<div id="cards-demo-portal" class="style-rhea theme-neutral" />`.
4. `pages/examples.rs`: Remove old inline `ExamplesNav`. Render `ActiveTheme {}` + `PageHeader` + `PageNav { id: "examples", class: "flex" }` (`ExamplesNav { class: "flex-1 overflow-hidden" }` + `ThemeSelector { class: "mr-4 hidden md:flex" }`) + `div.container-wrapper.flex.flex-1.flex-col.section-soft.pb-6` > `div.container.flex.flex-1.scroll-mt-20.flex-col.theme-container` > bordered card frame (`has-[[data-slot=rtl-components]]` override) wrapping `MonoxusConfig { default_portal_to: Some(PortalHost::named("examples-theme-portal")), ... }` + sibling `<div id="examples-theme-portal" class="theme-container" />` + trailing `{()}` hydration anchor.

---

## 3. Verification & Live Browser Proof Matrix

All Cargo checks run strictly serialized (stop `dx serve` before editing/testing):

1. **Track P5 Registry Tests**: `cargo test --lib scroll_area` & `cargo test --lib select` in `ui/shadcn-dioxus/crates/registry`.
2. **Site Host & Worker Tests**: `cargo test --features server` in `ui/shadcn-dioxus/site` (including new `ActiveTheme` CSS builder and `MessageScrollerDemo` chunker unit tests) + Worker route/SSG tests.
3. **WASM & Tailwind Build**: Rebuild `site/assets/tailwind.css` + `cargo check --target wasm32-unknown-unknown --features web` in `ui/shadcn-dioxus/site` (0 errors, 0 warnings).
4. **Live `ego-browser` Proofs (`http://127.0.0.1:8085`, `1920×1080`, `1440×900`, `1280×800`, `390×844`)**:
   - **Home `/`**:
     - `PageHeader` + `.style-luma` CTA `h-[35px]` verified; 0 `PageNav`/`ExamplesNav`/`ThemeSelector` on `/`.
     - `CardsDemo` column counts: 5 cols at `1920px`, 4 cols at `1440px`, 3 cols at `1280px`, 1 col at `390px` (0 horizontal overflow).
     - `.theme-neutral` computed vars verified (`--primary`, `--chart-1..5`).
     - Interactive overlays: open `UIElements` `AlertDialog` & `DropdownMenu`, `PayoutThreshold` `Select`, `Payments` `DropdownMenu` — confirm DOM mounts inside `#cards-demo-portal`, inherits `.style-rhea.theme-neutral`, has zero clipping and paints above `z-20` bottom fade & `SiteHeader`.
     - `MessageScrollerDemo`: click Send -> observe streaming chunks -> verify `scroll_anchor` / `MessageScrollerButton` -> click Reset -> returns to `Empty`.
   - **`/examples` & `/examples/dashboard`**:
     - `PageHeader` + `PageNav` (`ExamplesNav` horizontal scroll via Track P5 `ScrollArea`, `"Examples" -> /` + 5 tabs + `RTL` blue dot + `ThemeSelector`).
     - Switch `ThemeSelector` to `"blue"` / `"rose"` -> confirm `<style id="shadcn-active-theme">` updates `--primary` inside `.theme-container` AND inside `#examples-theme-portal` without leaking onto `ThemeSelector` popup or `SiteHeader`; reload persists via `localStorage["shadcn-dioxus-active-theme"]`; navigating back to `/` removes `#shadcn-active-theme`.
     - Embedded `Sidebar` (`SidebarCollapsible::None`) stays strictly inside bordered card frame (`position !== "fixed"`, zero `SiteHeader`/`SiteFooter` overlap).
     - `ChartAreaInteractive` `ToggleGroup` switches `90d` / `30d` / `7d` cleanly with non-overlapping X-axis ticks.
     - Table tab switch, row selection `Checkbox`, column visibility toggle, and clicking row header opens right `Drawer` detail viewer cleanly.
   - **`/examples/authentication`**:
     - Frameless 2-col split (no inner bordered `Card`), top-right `Login` toggle switches copy, email submit shows `Spinner` and resets cleanly.
   - **`/examples/{tasks,playground,rtl}` & Mobile `390×844`**:
     - Zero double-borders inside `.theme-container` frame; `/examples/rtl` activates `has-[[data-slot=rtl-components]]` (`border-width: 0px`, transparent bg); `390×844` has visible `PageNav` + live examples and zero page-level horizontal overflow; zero hydration/console errors across all routes.
5. **Read-Only Conformance Audit**: Spawn `s2-final-audit` (`gemini-4-neon-high`) verifying every ledger item against code + live proof outputs (`0 Critical / 0 Major`).

---

## 4. Track P6 QA Resolution & Dioxus Upstream Dogfooding (`U1`/`U2`/`U3`/`U5`)

### 4.1 User QA Items & Live-Verified Resolutions

| Area | Status | Implementation | Verification Evidence |
|---|---|---|---|
| Modal portal host `inert` / freeze (`AlertDialog` & `Customize Columns`) | `[runtime-proven]` | `ui/monoxus` `PortalTeleportReshieldContext` pre/post-teleport LIFO release + outer-to-inner reshield; `Popover` `portal_id` included in `modal_keep_ids`. | `ui/monoxus` host + WASM check pass; native `nextest` 867/867 pass. Live `ego-browser`: real pointer click on `Alert Dialog` -> `#cards-demo-portal` `inert: null`, `activeInsideDialog: true`, `"Don't allow"` closes with 0 `[inert]` elements remaining and focus restored to `alert-dialog-trigger`; `Customize Columns` hover `highlighted: true`, click toggles `aria-checked: true->false`, `colsAfter: 7`, `menuStillOpen: true`. |
| `DropdownMenu` transitions & destructive red color | `[runtime-proven]` | `site/src/design_system.rs` unconditional `MutationObserver` `sync_menu_color` stripping `cn-menu-translucent` in `default` mode. | Live `ego-browser`: `hasTranslucentClass: false`, `animationName: "enter"`, `destructiveColor: "lab(63.7053 60.745 31.3109)"`. |
| `Switch` LTR & RTL geometry | `[runtime-proven]` | `crates/registry/styles/style-{rhea,luma,sera}.css` `group-data-[size=default|sm]/switch:` `(0,3,0)` specificity parity; `site/assets/input.css` LightningCSS-safe `@layer utilities` `[dir="rtl"] [data-slot="switch"] > [data-slot="switch-thumb"]` negation with nested `[dir="ltr"]` restore. | `xtask` 12/12 pass. Live `ego-browser`: LTR `overflowRight: -2`; RTL checked `overflowLeft: -1`, `overflowRight: -15`, `computedTranslate: "calc(-100% + 2px)"`; RTL unchecked `overflowLeft: -15`, `overflowRight: -1`. |
| Default layout `layout-full` | `[runtime-proven]` | `site/index.html` + `site/src/theme.rs` default layout set to `layout-full`. | Live `ego-browser` after clearing `shadcn-dioxus-layout`: `hasLayoutFull: true`, `hasLayoutFixed: false`, `headerWidth: 1857` at `1920px`. |
| Scrollbar layout shift | `[runtime-proven]` | `site/assets/input.css` `html:not(:has([data-slot="designer"])) { scrollbar-gutter: stable; }` + `U1` native Tailwind v4.3.5 `scrollbar-thin` / `scrollbar-gutter-stable`. | Live `ego-browser`: `htmlScrollbarGutter: "stable"`; `MessageScroller` `scrollbarWidth: "thin"`, `scrollbarGutter: "stable"`. |
| `/examples` -> `/examples/dashboard` redirect | `[runtime-proven]` | 308 Cloudflare Worker redirect + SPA `navigator.replace`. | `site/worker` 39/39 pass. Live `ego-browser`: `/examples` redirects to `/examples/dashboard`. |
| `Acme Inc.` `IconInnerShadowTop` SVG paths | `[runtime-proven]` | Updated `Acme Inc.` brand icon SVG paths to `IconInnerShadowTop`. | Live `ego-browser`: `hasIconInnerShadowTop: true`. |
| `/docs/components` strict A–Z sorting | `[runtime-proven]` | Enforced alphabetical ordering across sidebar, new components, and all components lists. | `site` host tests 21/21 pass. Live `ego-browser`: sidebar 73 items `Accordion..Typography` `sorted: true`, `#new-components` 9 items `sorted: true`, `#all-components` 73 items `Accordion..Typography` `sorted: true`. |
| Chart mouse/tooltip hover & SVG `preserveAspectRatio` + `linearGradient` + `minTickGap` | `Deferred` | Deferred to **Wave S3 (Track P7)**. | Recorded as out of scope for Track P6; tracked for Wave S3 (Track P7). |

### 4.2 Upstream `dioxus-fork` Dogfooding Status (`GoCoder7/dioxus` vs `DioxusLabs/dioxus@53c8f4555`)

| Track | Branch / Commit | Status | Scope & Verification Evidence |
|---|---|---|---|
| **U1** | `pr/dx-tailwind-v4-3-5` (`9059d8404`) | `[runtime-proven]` | Upgraded `dx` Tailwind CLI `v4.1.5` -> `v4.3.5`. Live-proven with `tailwindcss@v4.3.5` and zero `@utility scrollbar-*` polyfills. |
| **U2** | `fork/u2-macho-tlv-hotpatch` (`b1537b4f7`) | `[runtime-proven]` | macOS Mach-O TLV forwarding rebased from `#5808`. Unit tests pass, `clippy` 0 warnings, and live `--hot-patch` SSR HTTP 200 with 0 `spawn_local` panics. |
| **U3** | `fork/u3-markerless-hydration-6087` (`82617d4b1`) | `[runtime-proven]` | Cherry-picked `#6087` (fixes `#6086`). Removed all 13 `{()}` hydration anchors from `site/src/`. Live browser verification: `errors: []`. |
| **U4** | Upstream Issue/RFC pending user approval + downstream tracking | `Pending` | `dioxus-web` intra-document DOM `Portal` targets (`MultiWriter` / `#main` listener root cause). |
| **U5** | `fork/u5-reactive-document-head` (`0dd6cebdb`) | `[runtime-proven]` | Keyed `upsert_head_element` / `remove_head_element` with `ScopeId::ROOT`-queued `WebDocument` mutations, `HeadKeyRegistry`, and SSR keyed head. Migrated `ActiveTheme` and `PageHead` to declarative `document::Style` / `Meta` / `Link`. Live SPA route transitions (`/examples/dashboard` -> `/docs/installation` -> `/docs/components`) verified: `activeThemeStyleCount: 1 -> 0`, `canonicalCount: 1`, `errors: []`. |
