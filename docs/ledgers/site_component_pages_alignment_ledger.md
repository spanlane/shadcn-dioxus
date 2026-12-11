# Exhaustive Feature & Remediation Ledger: `ui-sdk` / `monoxus` Upstream Track, `shadcn-dioxus` Track P8 & 73 Component Pages Alignment

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/site_component_pages_alignment_ledger.md`  
**Workstream**: `shadcn-dioxus/site` Individual Component Pages Alignment (`/docs/components/<slug>`, 73 existing pages) + Prerequisite `ui-sdk` / `monoxus` / `shadcn-dioxus` Remediation  
**Truth State**: `[verified — complete]` *(Wave S-New `code-block` & `trace` deferred per `CP-DEC-10`)*  
**Reference Baselines**:
- `ui/reference/shadcn-ui` (`apps/v4/content/docs/components/{radix,base}/*.mdx`, `apps/v4/registry/bases/radix/{ui,examples}/*`, `apps/v4/components/{component-preview*,component-source,language-selector}.tsx`, `packages/shadcn/src/tailwind.css`)
- `ui/reference/shadcn-svelte` (`docs/content/components/*.md`, `docs/src/lib/registry/{ui,examples}/*`, `docs/src/lib/components/*`)
- `ui/reference/bits-ui` (`docs/content/components/{date-field,date-range-field,meter,range-calendar,rating-group,time-field,time-range-field,toolbar}.md` — authoritative baseline for the 8 Dioxus-extra components)
- `ui/reference/radix-ui`, `ui/reference/sonner`, `ui/reference/svelte-sonner`
- Local Substrates: `ui/ui-sdk`, `ui/monoxus`, `ui/shadcn-dioxus/{crates/primitives,crates/registry,crates/cli,xtask,site}`, `dioxus-fork` (`dogfood/main`), `blitz` (`techton-main-v0.3.13`)
- Scout Artifacts: `component_pages_scout_report.md` (9 read-only scouts across all 75 components + shared infra), `upstream_root_cause_report.md` (4 vertical-slice root-cause scouts)

---

## 1. Locked Decisions & Explicit Divergences (Ratified & Verified)

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **CP-DEC-01** | Upstream-first remediation in `ui-sdk` + `monoxus` (Track U-Monoxus) before docs/demos | `AGENTS.md` (zero workarounds); `ui-sdk/src/{combobox,toast,calendar,pin_input}`, `monoxus/src/{combobox,toast,calendar,pin_input,resizable,tooltip}` | Fix all 6 primitive-layer root causes upstream in `ui-sdk` / `monoxus` rather than working around them in `crates/registry` or `site/src/demos/`: (1) `combobox` filtering / `auto_highlight` / `QueryFreeze` / `ComboboxEmpty`; (2) `toast` multi-viewport `TOAST_WATCHER` / `ToastPortal` / `toaster_id` store isolation / `toast::update()`; (3) `calendar` & date-time `ah:01M8KSFY` SSR-deterministic `local_today` + snapshot `locale`; (4) `pin_input` `input_class`; (5) `resizable` remove inline `width: 100%; height: 100%;`; (6) `tooltip` `disabled`/`hidden` suppression without unmounting trigger. |
| **CP-DEC-02** | `SelectPosition` default -> `Popper` (matching `monoxus::select` & `shadcn-svelte`) | `monoxus/src/select/{content.rs:515-569,runtime.rs:477-500}`, `reference/shadcn-svelte/.../select-content.svelte:23-48` | Change `SelectPosition` `#[default]` in `crates/registry/src/ui/select.rs:41-59,333` from unimplemented `ItemAligned` to `Popper` so default `<SelectContent>` retains open/close animations and `--radix-select-trigger-width` viewport sizing. Defer true Radix 6-node `ItemAligned` layout engine to a future dedicated feature track. |
| **CP-DEC-03** | `crates/registry/src/ui/mod.rs` explicit re-exports + standalone Copy-Own `pub use` parity | `crates/registry/src/ui/mod.rs:70-147`, `ui/{sonner,toast,date_field,date_range_field,time_field,time_range_field,slider}.rs` | Replace glob `pub use <mod>::*;` in `ui/mod.rs` with explicit re-exports (preserving every existing public consumer import on `use shadcn_dioxus::*` while eliminating silent `pub mod toast;` shadowing of `sonner::toast`). Add complete `pub use` of public argument types in each standalone component module so Copy-Own CLI installs compile standalone without `E0252` collisions in the monolithic crate. |
| **CP-DEC-04** | Fix P0 Copy-Own CLI `target` path bug (`registry.json` + `crates/cli`) | `crates/registry/registry.json`, `crates/cli/src/config.rs:171-186`, `crates/cli/src/updaters/update_mod.rs:43`, `crates/cli/tests/cli_e2e.rs` | Omit `"target": "components/ui/*.rs"` on non-`registry:file` items in `crates/registry/registry.json` (so `ResolvedPaths` + `src_root` + user `aliases` govern placement), normalize `src/` prefix in `crates/cli/src/config.rs:205-231`, and add a `cli_e2e` test consuming real `xtask`-compiled style JSON to prove files land inside `src/` and `mod.rs` declarations are written. |
| **CP-DEC-05** | Blitz dual-host CSS guardrails & `.shimmer` / `scroll-fade` alignment | `crates/registry/src/styles.rs:100-107`, `blitz-dom/src/stylo/prefs.rs:9-10,37`, `blitz-paint/.../background.rs:142-215`, `docs/DECISION_LOG.md:27` | (a) Keep `:has()` fallback props (`has_icon`, `has_action`, `has_content`, `has_checkbox`, `has_cover`, `has_footer`, etc.) until `DioxusLabs/blitz#1826` lands (tracked at `spanlane/blitz#38`). (b) Keep `monoxus` `Presence::data_starting_style()` + `toast` `data-mounted="false"->"true"` for `@starting-style`. (c) Track `@container` (`FieldOrientation::Responsive` Blitz fallback to `flex-col`, `spanlane/blitz#39`) and Vello `backdrop-filter` (`spanlane/blitz#9`) as documented Blitz limitations. (d) Add Blitz-safe `.shimmer` in `crates/registry` using `-webkit-background-clip: text` (verified supported in Blitz v0.3.13) without `oklch(from currentColor ...)` or `color-mix(...)`. (e) Keep `scroll-fade*` Web-only in `site/assets/input.css` until the upstream `DioxusLabs/blitz` `scroll-driven-animations` pref PR lands, after which `@supports (animation-timeline: scroll())` becomes safe in `SHADCN_BASE_CSS`. |
| **CP-DEC-06** | **RTL Styling Strategy (`crates/registry` vs `site/` `## RTL` previews)** *(Decision to ratify)* | `reference/shadcn-ui/.../styles/style-nova.css`, `reference/shadcn-ui/.../examples/radix/switch-rtl.tsx:12-13`, `crates/cli/src/transform_rtl.rs:13-53`, `blitz/packages/blitz-dom/assets/default.css:166,992` | Upstream `shadcn-ui` keeps physical CSS in `style-*.css` and compiles a duplicate `ui-rtl/` directory for docs previews. Because Rust/Dioxus `site/` imports the single `shadcn-dioxus` crate directly and Blitz v0.3.13 supports logical CSS + Tailwind `rtl:*` (`[dir="rtl"]` fallback): **(Recommended)** Revert outdated `DEC-B5-05`/`06` workarounds (`message_scroller.rs:22` `inset-s-1/2`, `questionnaire.rs:34` `ms-auto`), add `rtl:-translate-x-*` on `.cn-switch-thumb` and `cn-rtl-flip` on `StarHalf`/`DataTable` chevrons, and convert physical directional rules in `crates/registry` (`ui/*.rs` + `style-*.css`) to logical utilities (`ps`/`pe`/`ms`/`me`/`start`/`end`/`border-s`/`rounded-s`/`text-start`) so both crate consumers and `site/` `## RTL` previews work natively without duplicating 72 modules into `ui_rtl/` (keeping `crates/cli/src/transform_rtl.rs` as an idempotent safety net). |
| **CP-DEC-07** | Multi-demo architecture & WASM bundle size hygiene (`site/build.rs`, `demos/mod.rs`, `DocsCopyPage`) | `site/build.rs:289-315,1264-1275,1707-1714`, `site/src/demos/mod.rs:3-33`, `site/src/components/docs_copy_page.rs` | Move flat `site/src/demos/<slug>_demo.rs` to recursive `site/src/demos/<snake>/*.rs` (e.g. `demos/accordion/{demo,basic,multiple,disabled,borders,card,rtl}.rs` -> keys `accordion-demo`, `accordion-basic`, ...). Emit `demo_source(name)` + `highlighted_demo(name)` from `build.rs` (eliminating duplicate `include_str!` in `demos/mod.rs`). Switch `DocsCopyPage` `Copy Page` to fetch the already-generated `/docs/<slug>.md` (eliminating 3× static string bloat in WASM at 400+ demos, with clean fallback). |
| **CP-DEC-08** | `ComponentPreview`, `ComponentSource`, `DocRenderer` & `/docs/rtl` infrastructure parity | `site/build.rs`, `site/src/components/{component_preview,component_source,doc_renderer,code_block,callout}.rs`, `site/assets/input.css`, `site/src/main.rs` | (a) Add `preview_class` (`previewClassName`), `class` (`className`), `direction` (`"ltr"|"rtl"` + `DirectionProvider` + shared `LanguageSelector` for `en`/`ar`/`he` + `/docs/rtl`), and `preview_type` (`"example"|"component"|"block"` iframe to `/view/nova/<name>`) on `ComponentPreview`, plus v4 outer `<figure>/<figcaption>` `caption`. (b) Add `@source "../content";` in `site/assets/input.css`. (c) Add `src`, `max_lines`, `class`, `[&>pre]:max-h-96`, `hooks` indexing, and extension-based `language` inference on `ComponentSource`. (d) Emit typed `DocBlock::Paragraph`/`Heading` (or fix `display: contents` sibling rhythm) in `build.rs`/`DocRenderer`; fix multi-line tags, recursive `<Callout>`, `/pattern/` char highlights, `diff` highlighting, raw string `r#"..."#`, untitled collapsible `Copy` 6px alignment, and `zsh` CLI detection. (e) Mount a single root `<Toaster />` in `site/src/main.rs` (isolated from `Toast` demos via Track U-Monoxus `toaster_id`). (f) Decouple `button.md` unit-test fixtures (`docs_data.rs:273-338,495-516`) into synthetic test fixtures. (g) Keep `S1-DEC-05` header without external `Docs`/`API Reference` badges (API links live in `## API Reference` body, matching `shadcn-ui` v4). |
| **CP-DEC-09** | Standard structure for all 73 existing component pages + intentional Dioxus divergences | `component_pages_scout_report.md` §2 & §5; `site/content/components/*.md` | Every component page follows v4 / Svelte / Bits-UI depth: Hero `<ComponentPreview>`, `## Installation` (`Command`/`Manual` listing exact crate deps `monoxus`/`shadcn-dioxus-primitives` + peer UI deps + root setup steps like `Toaster`/`TooltipProvider`/`--chart-*`/`--sidebar-*`), compilable `## Usage` (using `child: Callback::new(...)`, never nested `<button>`), `## Composition` ASCII tree (where applicable), full multi-example sections, `## RTL` preview (for components with v4 RTL), `## API Reference`, and clean user-facing `## Accessibility` (zero internal engine jargon, zero `ah` UIDs `01M8KSFY`, zero sprint copy `Wave B1`/`38 registry components`). Preserve idiomatic Dioxus divergences: `child: Callback<Vec<Attribute>, Element>` over `asChild`, pure-Rust `DataTable<T>` + `DataTableState` over TanStack Table, pure-Rust `Chart` primitives over Recharts, `monoxus::carousel` over Embla, `monoxus::combobox` standalone over Svelte `Popover+Command`, `Calendar` + `RangeCalendar` split, typed Rust enums (`CheckedState`, `SliderValue`, `PinInputPattern`, `AccordionMode`), and `bits-ui`-grade depth for the 8 Dioxus-extra components. |
| **CP-DEC-10** | Scope boundary for missing upstream components (`code-block`, `trace`) & deferred features | `component_pages_scout_report.md` §4D & §6 | Defer `code-block` (22 previews + pure-Rust highlighter) and `trace` (16 previews + `ui/trace.rs` + `.cn-trace*`) to a dedicated **Wave S-New** ledger immediately following the 73 existing component pages (update `PAGES_NEW` in `docs_data.rs` cleanly). Defer `Calendar::show_week_number` and `SelectPosition::ItemAligned` until explicitly prioritized. |

---

## 2. Bounded Work Slices, Owned Files & Verification Assertions

### Phase 0 — Quick Live Baseline Check (`site/src/components/code_block.rs:38`)
- **Action**: Live-verify committed `code_block.rs:38` (`h-10` terminal header) on `/docs/components/accordion` via `ego-browser` against `dx serve --web --addr 127.0.0.1 --port 8085`.
- **Assertion**: Terminal header height `40px`, `CopyButton` (`size-7`, `top-1.5 right-2`) centered vertically with zero overlap against `border-b`.

---

### Track U-Monoxus — Upstream `ui-sdk` + `monoxus` Remediation (Prerequisite)

#### Slice U.1 — `combobox` Filtering, `auto_highlight`, `QueryFreeze` & `ComboboxEmpty`
- **Owned Files**:
  - `ui/ui-sdk/src/combobox/{types.rs,relationships.rs,state.rs,attrs.rs,registry.rs,mod.rs,tests.rs}`
  - `ui/monoxus/src/combobox/{mod.rs,runtime.rs,components/{mod.rs,root.rs,input.rs,content.rs,viewport.rs,item.rs,empty.rs,group.rs}}`
  - `ui/monoxus/tests/combobox_test.rs`
- **Requirements**:
  1. `ui-sdk`: Add `ComboboxPart::Empty`, `empty_id()`, `ComboboxEmptyAttrs`, `data_empty` on `ComboboxContentAttrs`/`ComboboxViewportAttrs`, `ComboboxFilterMode::None` (or `should_filter: bool`), filtered-slice keyboard navigation helpers (`resolve_input_keydown` operating on matching items only), and optional `group_id` on `ComboboxRegisteredItem`.
  2. `monoxus`: Plumb `should_filter`, `filter_mode`, `auto_highlight`, `highlight_item_on_hover`, and `ComboboxQueryFreeze` through `ComboboxRootProps` & `ComboboxRuntime`; gate `ComboboxItem` rendering on query match (preserving option registration so cleared queries restore all items); emit `data-empty` on `ComboboxContent`/`ComboboxViewport` when visible match count is 0; add `monoxus::combobox::ComboboxEmpty`; update `reconcile_highlight_for_input` & `handle_input_keydown` to respect `ComboboxAutoHighlight` and filtered items only.
- **Failure-Mode Assertions**:
  - Typing a non-matching query hides all non-matching `ComboboxItem`s, sets `data-empty=""` on content, mounts `ComboboxEmpty`, and pressing `ArrowDown`/`Enter` does NOT select hidden items.
  - Clearing the query restores all registered `ComboboxItem`s and hides `ComboboxEmpty`.
  - `ComboboxAutoHighlight::InputChange` / `Always` highlights the first matching enabled item on query change without jumping to filtered-out items.
  - `should_filter: false` disables built-in filtering for consumer-filtered / async lists.
  - `ui/ui-sdk/scripts/verify.sh` + `ui/monoxus/scripts/verify.sh` pass.

#### Slice U.2 — `toast` Multi-Viewport `TOAST_WATCHER`, `ToastPortal`, Store Isolation & `toast::update()`
- **Owned Files**:
  - `ui/ui-sdk/src/toast/{types.rs,state.rs,attrs.rs,mod.rs}` (if `toaster_id` / `ToastPart::Portal` added)
  - `ui/monoxus/src/toast/{mod.rs,types.rs,state.rs,runtime.rs,components/{mod.rs,provider.rs,viewport.rs,root.rs,portal.rs}}`
  - `ui/monoxus/tests/toast_test.rs`
- **Requirements**:
  1. Replace single-slot `TOAST_WATCHER` (`runtime.rs:369,516-554`) with a ref-counted `BTreeSet<String>` of mounted viewport IDs; give each `ToastViewport` a unique ID (parameterized by position/toaster ID) so mounting N viewports never tears down peer watchers and unmounting one keeps remaining watchers alive.
  2. Support position-filtered rendering and per-position `ToastStackLayout` heights in `ToastViewport` so per-toast `ToastOptions.position` routes to the matching corner viewport.
  3. Add `monoxus::toast::ToastPortal` backed by `render_overlay_portal` (matching `DialogPortal`/`PopoverPortal`).
  4. Add `toaster_id: Option<String>` (or scoped `Signal<ToastStore>` context) so `Sonner` and `Toast` can coexist on the same page without cross-firing into each other's viewports.
  5. Add imperative `toast::update(id, ...)` that re-arms auto-dismiss timers when transitioning out of `ToastType::Loading`.
- **Failure-Mode Assertions**:
  - Mounting 2+ `ToastViewport`s (e.g. `TopLeft` + `BottomRight`) preserves global hotkey/visibility watchers; unmounting 1 viewport does not kill the remaining viewport's watcher.
  - Dispatching a toast with `position: Some(ToastPosition::TopLeft)` while default is `BottomRight` renders in the `TopLeft` viewport only.
  - Isolated `toaster_id` queues do not leak items between `Sonner` and `Toast`.
  - `toast::update()` transitioning `Loading -> Success` arms dismissal timer and updates content generation.

#### Slice U.3 — `calendar` / Date-Time `ah:01M8KSFY`, `pin_input` `input_class`, `resizable` Inline Size & `tooltip` Suppression
- **Owned Files**:
  - `ui/ui-sdk/src/{calendar/types.rs,range_calendar/types.rs,pin_input/attrs.rs}`
  - `ui/monoxus/src/{calendar/runtime.rs,range_calendar/runtime.rs,date_field/components.rs,date_range_field/components.rs,date_picker/components.rs,date_range_picker/components.rs,pin_input/components/root.rs,resizable/components.rs,tooltip/components/{root.rs,content.rs}}`
  - `ui/monoxus/tests/{calendar_test.rs,pin_input_test.rs,resizable_test.rs,tooltip_test.rs}`
- **Requirements**:
  1. `ah:01M8KSFY`: Make `local_today` hydration-deterministic across `calendar`, `range_calendar`, `date_field`, `date_range_field`, `date_picker`, `date_range_picker` (explicit `today` prop/context + post-hydration `use_effect` sync when unpinned on SSR/SSG). Expose resolved `locale` on `CalendarSnapshot` & `RangeCalendarSnapshot` in `ui-sdk`.
  2. `pin_input`: Add `input_class: Option<String>` to `monoxus::pin_input::PinInputRootProps` wired onto `<input>`, and remove conflicting inline `cursor` in `ui-sdk/src/pin_input/attrs.rs:122-127`.
  3. `resizable`: Remove inline `width: 100%; height: 100%;` from `monoxus/src/resizable/components.rs:283` so consumer `w-*`/`h-*` utilities take effect.
  4. `tooltip`: Add `disabled: bool` on `TooltipRootProps` (suppresses hover/focus opening without emitting HTML `disabled` on `TooltipTrigger` or triggering `ControlledModeSwitch`) and/or `hidden: bool` on `TooltipContentProps`.
- **Failure-Mode Assertions**:
  - Unpinned SSR render followed by client hydration on a different date produces zero hydration mismatch, then updates `data-today` post-hydration.
  - `PinInputRoot { input_class: "cn-input-otp-input disabled:cursor-not-allowed" }` renders class on `<input>`, not outer container.
  - `ResizablePanelGroup { class: "h-[200px]" }` computes `200px` height (not clobbered by inline `height: 100%`).
  - Toggling `TooltipRoot { disabled: true -> false }` keeps trigger DOM node identity & focus intact with zero `ControlledModeSwitch` diagnostics.

---

### Track P8 — `shadcn-dioxus` (`crates/primitives`, `crates/registry`, `crates/cli`) Remediation

#### Slice P8.1 — `crates/primitives` & `crates/cli` P0 Fixes
- **Owned Files**:
  - `crates/primitives/src/message_scroller/{components.rs,runtime.rs}`
  - `crates/registry/registry.json`
  - `crates/cli/src/config.rs`
  - `crates/cli/tests/cli_e2e.rs`
- **Requirements**:
  1. Change `MessageScrollerRootProps::default_scroll_position` default to `None` and simplify `runtime.rs:164-177` to `r.or(p).or(Some(DefaultScrollPosition::End))` (matching its 4 sibling props).
  2. Omit `"target"` for standard `registry:ui`/`registry:hook`/`registry:lib` items in `crates/registry/registry.json`, normalize `src/` prefix in `crates/cli/src/config.rs:205-231`, and add a `cli_e2e` test consuming `xtask`-compiled JSON verifying files install under `src/components/ui/*.rs` and `mod.rs` is updated.

#### Slice P8.2 — `crates/registry` Functional Bugs & Explicit Re-Exports
- **Owned Files**:
  - `crates/registry/src/ui/{mod.rs,combobox.rs,select.rs,checkbox.rs,sonner.rs,toast.rs,drawer.rs,sidebar.rs,date_picker.rs,calendar.rs,range_calendar.rs,resizable.rs,label.rs,data_table.rs,message_scroller.rs,questionnaire.rs,radio_group.rs,native_select.rs,pagination.rs,meter.rs,input_otp.rs}`
  - `crates/registry/src/icons.rs`
  - `crates/registry/assets/shadcn.css`
  - `crates/registry/styles/style-*.css`
- **Requirements**:
  1. `combobox.rs`: Forward `should_filter`, `filter_mode`, `auto_highlight`; wire `monoxus::combobox::ComboboxEmpty` + `is_empty()`; guard `ChevronDown` when `props.child.is_some()`; render `ComboboxClear` only when value/input is non-empty.
  2. `select.rs`: Switch `SelectPosition` `#[default]` to `Popper`.
  3. `checkbox.rs` + `shadcn.css` + `style-*.css`: Add `CheckboxIndicatorIcon` reading `monoxus::checkbox::use_checkbox_context().checked_state()` -> `Minus {}` (`Indeterminate`) vs `Check {}` (`Checked`); add `@custom-variant data-indeterminate` + indeterminate primary fill styling on `.cn-checkbox`.
  4. `sonner.rs` + `toast.rs` + `ui/mod.rs`: Respect `store.config.position`; group visible toasts into per-position `ToastViewport`s; wire `monoxus::toast::ToastPortal` and isolated `toaster_id`; add `ToastManager::{promise, update}`; replace glob `pub use <mod>::*;` in `ui/mod.rs` with explicit re-exports and add full standalone `pub use`s in `toast.rs`, `date_field.rs`, `date_range_field.rs`, `time_field.rs`, `time_range_field.rs`, `slider.rs`.
  5. `drawer.rs`: Remove inline `edge_style` (`:435-444`); render interactive `DrawerHandle` behind `show_handle: bool = true` (`:469-472`).
  6. `sidebar.rs`: Fix `set_open` uncontrolled + `on_open_change`; keep `Tooltip` mounted via `disabled: !show_tooltip` (zero remount/focus loss) + `delay_duration: 0`; resolve tooltip side from `SidebarSide` + `use_direction()`; use `data-[side=left]:w-(--sidebar-width) data-[side=right]:w-(--sidebar-width)` for mobile `SheetContent`.
  7. `date_picker.rs`: Omit `data-empty` attribute when `!is_empty`; forward `dir`.
  8. `calendar.rs` & `range_calendar.rs`: Use resolved `locale` (from snapshot/props) in `DropdownYears` instead of hardcoded `CalendarLocale::EnUs`.
  9. `resizable.rs`: Remove inline `min-width/height: 4px` and redundant `base_style` (restore 1px `w-px`/`h-px` + `after:w-1` hit target).
  10. `label.rs`: Add `data-disabled:pointer-events-none data-disabled:opacity-50` for `<label>`'s own `data-disabled`.
  11. `data_table.rs`: Replace bare `fn(&T) -> Element` with `CellRenderer<T>(Rc<dyn Fn(&T) -> Element>)` (`Clone` + `Rc::ptr_eq` `PartialEq` + `From<fn(&T) -> Element>`).
  12. `input_otp.rs`: Pass `cn-input-otp-input disabled:cursor-not-allowed` + `props.class` via `monoxus`'s new `input_class`.
  13. `message_scroller.rs`: Default `default_scroll_position` to `None`; revert `left-1/2 -> inset-s-1/2`. `questionnaire.rs`: Revert `ml-auto -> ms-auto`. `radio_group.rs:111`: Strip `Per DEC-B2-01` comment leak.
  14. Missing `.cn-*` hooks: `native_select.rs:36` (`cn-native-select-wrapper`), `pagination.rs` (4 `.cn-pagination*` hooks + `PaginationLink::child`), `meter.rs` (`.cn-meter`/`.cn-meter-indicator`).
  15. Icons & CSS: Add missing Lucide icons to `crates/registry/src/icons.rs` (`Bookmark`, `Bold`, `Italic`, `Underline`, `Save`, `ArrowUpRight`, `Terminal`, `Globe`, etc.); add Blitz-safe `.shimmer` utility in `shadcn.css` (without `oklch(from ...)` / `color-mix()`); apply CP-DEC-06 RTL logical CSS alignment (`switch-thumb` `rtl:-translate-x-*`, `StarHalf` `cn-rtl-flip`, `DataTable` chevrons `cn-rtl-flip`, logical directional classes per ratified decision).
- **Failure-Mode Assertions**:
  - `cargo test -p shadcn-dioxus-registry --lib`, `cargo test -p xtask`, `cargo test -p shadcn-dioxus-cli`, and Blitz native integration tests (`tests/native_*` + `examples/playground` via `blitz-host`) all pass with zero warnings.
  - Regression tests for every fixed defect (combobox filtering/empty, date-picker non-empty color, sonner multi-position, checkbox indeterminate icon+fill, sidebar uncontrolled+callback & no focus loss, drawer single interactive handle & class bg override, select default Popper, resizable 1px divider, CLI real-JSON install under `src/` + `mod.rs`).

---

### Track S-Infra — Shared Docs-Site Infrastructure (`shadcn-dioxus/site`)
- **Owned Files**:
  - `site/build.rs`
  - `site/assets/input.css`
  - `site/src/{main.rs,docs_data.rs,demos/mod.rs}`
  - `site/src/components/{component_preview.rs,component_source.rs,doc_renderer.rs,code_block.rs,callout.rs,docs_copy_page.rs,doc_page_header.rs,sidebar_nav.rs,language_selector.rs}`
  - `site/src/pages/components_index.rs`
  - `site/content/docs/rtl.md` (new `/docs/rtl` guide)
- **Requirements**:
  - Implement all items in **CP-DEC-07** and **CP-DEC-08** (recursive `src/demos/<comp>/*.rs` registry, `DocsCopyPage` `/docs/<slug>.md` fetch, `ComponentPreview` `preview_class`/`class`/`direction="rtl"`+`LanguageSelector`/`type="block"`/outer `caption`, `@source "../content";`, `ComponentSource` `src`/`hooks`/`max_lines`/`max-h-96`, `DocRenderer` typed `Paragraph`/`Heading` fixing `display: contents` sibling breakage, `build.rs` parser edge cases & `diff`/`/pattern/`/`r#"..."#` highlighting, root `<Toaster />` in `main.rs`, `button.md` test decoupling, `PAGES_NEW` & mobile `SidebarNavList` / `ComponentsIndex` / `prev_next` alignment).
- **Failure-Mode Assertions**:
  - `site` host tests + WASM check + `site/worker` tests pass.
  - Live `ego-browser` proof on `http://127.0.0.1:8085`: `@source "../content";` emits classes from `.md` `previewClassName`; RTL preview switches `en`/`ar`/`he` updating `dir` & text; `type="block"` iframe renders `/view/nova/sidebar-07` cleanly; `DocsCopyPage` copies full markdown via `/docs/<slug>.md` fetch; `.steps > h3 + p` receives exact `!mt-2` margin; untitled collapsible `CodeBlock` aligns `Expand | Copy` at 0px vertical delta.

---

### Track S-Pages — 73 Existing Component Pages Alignment (8 Bounded Swarm Waves)

Executed in **8 non-overlapping Swarm waves** (matching the 8 scout batches, excluding `code-block` & `trace` per CP-DEC-10), each wave owning ONLY its `site/content/components/<slug>.md` + `site/src/demos/<snake>/*` files (with `site/src/demos/mod.rs` registration merged cleanly by coordinator between waves):

| Wave | Components (Count) | Key Must-Fix Highlights |
|---|---|---|
| **S-P1** | `accordion`, `alert`, `alert-dialog`, `aspect-ratio`, `attachment`, `avatar`, `badge`, `breadcrumb`, `bubble` (9) | Fix `accordion.md:54-57` compile error; interactive `BreadcrumbEllipsis` dropdown; `attachment`/`bubble` full v4 depth + purge `"Wave B1"` copy + fix `BubbleGroup` & reaction `aria-label`; real `<img>` in `aspect-ratio`; polymorphic `child` `<a>` in `badge` & `breadcrumb`; all multi-examples + `Composition` + `API Reference` + `RTL`. |
| **S-P2** | `button`, `button-group`, `calendar`, `card`, `carousel`, `chart`, `checkbox`, `collapsible`, `combobox` (9) | Remove leaked `button.md` test fixtures; wire `button-group` dropdown & remove outline separator; strip `01M8KSFY` from `calendar.md`; update stale `chart.md:108` for Track P7 + add `/charts` link & progressive tutorial; add indeterminate `checkbox` demo; `align="start"` + `child` button on `collapsible`; working filtered `combobox` demos + all multi-examples + `RTL`. |
| **S-P3** | `command`, `context-menu`, `data-table`, `date-field`, `date-picker`, `date-range-field`, `dialog`, `direction`, `drawer` (9) | Fix nested `<button>` in `dialog.md` & `drawer.md`; strip `01M8KSFY` from `date-picker.md`; add icons + `CommandDialog` to `command`; add Row Actions + cookbook to `data-table`; `<Callout>` + `bits-ui` examples for `date-field`/`date-range-field`; fix `direction.md` HTML `dir="rtl"` & symbol + real EN/AR demo; `drawer` `Minus`/`Plus` icons + `Sides`/`Nested`/`Non-Modal`/`Snap Points`/`Responsive Dialog`. |
| **S-P4** | `dropdown-menu`, `empty`, `field`, `hover-card`, `input`, `input-group`, `input-otp`, `item`, `kbd` (9) | Fix `input-group` DOM focus order + add Focus `<Callout>`; upgrade `field-demo` to checkout form; strip `"38 registry components"` from `item_demo.rs` & avoid upstream `variant="avatar"` typo; apply `*:max-w-xs` on all 14 `input` demos; add `DropdownMenuPortal` + `child` triggers; all multi-examples + `Composition` + `API Reference` + `RTL`. |
| **S-P5** | `label`, `marker`, `menubar`, `message`, `message-scroller`, `meter`, `native-select`, `navigation-menu`, `pagination`, `popover` (10) | Promote existing 480L `cards/message_scroller_demo.rs` + concept demos; fix broken `message.md:56-61` flex nesting + purge `"Wave B1"`; fix `navigation-menu` `overflow-visible` clipping + strip `"monoxus"` copy; add `aria-labelledby`/`aria-valuetext` on `meter`; reconcile `pagination` static vs stateful Usage/demo; full `marker`/`message` depth with `.shimmer`; `PopoverTrigger` `child` + `Button`. |
| **S-P6** | `progress`, `questionnaire`, `radio-group`, `range-calendar`, `rating-group`, `resizable`, `scroll-area`, `select`, `separator` (9) | Fix factual `scroll-area.md:68` `<ScrollBar>` guidance -> `orientation`; strip `01M8KSFY` from `range-calendar.md`; fix `rating-group` `Reset` bug (`allow_half`); add `aria-label` to `QuestionnaireInput` + 13 `questionnaire` demos; document `SelectItemData` `items` on `select`; replace `space-x-4` with `gap-4` in `separator`; all multi-examples + `RTL`. |
| **S-P7** | `sheet`, `sidebar`, `skeleton`, `slider`, `sonner`, `spinner`, `switch`, `table`, `tabs` (9) | Fix 2 compile errors in `sonner.md:47,54` + root `<Toaster />` install step + `Types`/`Description`/`Position`; fix nested `<button>` in `sheet.md`; expand `sidebar.md` 24-section guide + `type="block"` iframe + icons/`SidebarRail`; fix inaccurate `Loader2` in `spinner.md` + `data-icon="inline-start"`; replace dead form buttons in `tabs_demo.rs` with 4-tab Card showcase; 7 invoices + `Footer`/`Actions` in `table`; `gap-4` in `skeleton`. |
| **S-P8** | `textarea`, `time-field`, `time-range-field`, `toast`, `toggle`, `toggle-group`, `toolbar`, `tooltip`, `typography` (9) | Fix compile errors in `toast.md:56` (`on_click`) & `toggle-group.md:55` (`r#type:`); fix nested `<button>` in `tooltip.md:54-56` + root `TooltipProvider` step; `<Callout>` + `bits-ui` examples for `time-field`/`time-range-field`/`toolbar`; replace `"B/I/U"` text with real icons + `aria-label`; fix `typography` heading scale + `hide_code` hero + 13 standalone element previews + `RTL`. |

- **Per-Wave Verification Gate**:
  1. Serialized `cargo test` (`site` host tests + WASM `cargo check` + `site/worker` tests, zero warnings).
  2. Live `ego-browser` real pointer/keyboard proof across representative pages in the wave (`1280×800` & `390×844`): zero console/hydration errors, real interaction state transitions (filtering, open/close, focus, RTL switch, View Code reveal, Copy tooltip), and zero layout clipping.
- **Final Gate**: Read-only conformance audit comparing all code, docs, tests, and live proof evidence against this ledger.

---

## 3. Companion Upstream Track (Outside This Repo, `/issue-pr-standard`)

| Repo | Item | Status |
|---|---|---|
| `DioxusLabs/blitz` | Disable unimplemented `layout.css.scroll-driven-animations.enabled` pref (`prefs.rs:37`) | Published PR: `DioxusLabs/blitz#1880` (14/14 CI PASS, WPT diff verified) |
| `servo/stylo` -> `DioxusLabs/blitz` | PR 1: Servo mode `NonTSPseudoClass::Dir(Direction)` -> Issue/Companion: `blitz-dom` HTML directionality + `:dir()` | Published PR `servo/stylo#547` + Issue `DioxusLabs/blitz#1883` |
| `spanlane/blitz` | `[Tracking]` issues for `:has()` (`#38`), `@container` (`#39`), `line-clamp` (`#40`), SVG `currentColor` (`#41`), Vello `crispEdges` (`#42`), caret blink (`#11` -> `DioxusLabs/blitz#1882`); `DioxusLabs/anyrender#278`, `DioxusLabs/blitz#1881` (14/14 CI PASS) | Tracking + local dogfooding active |

---

## 5. Empirical Verification Proof

### Automated Test & Build Runs
- **Track U-Monoxus (`ui/ui-sdk` + `ui/monoxus`)**:
  - `ui-sdk` commits: `ed2e58e` (U.1 combobox), `c5e1439` (U.2 toast), `c78d219` (U.3 calendar/pin_input/resizable/tooltip); `ui/ui-sdk/scripts/verify.sh` exited `0`.
  - `monoxus` commits: `894e01b` (U.1 combobox), `467fabf` (U.2 toast), `8d3e2c5` (U.3 calendar/pin_input/resizable/tooltip); `ui/monoxus/scripts/verify.sh` exited `0` (`884/884` tests passed).
- **Track P8 (`ui/shadcn-dioxus` workspace)**:
  - `shadcn-dioxus-primitives`: `25/25` passed; `shadcn-dioxus-registry --lib`: `187/187` passed; `xtask`: `12/12` passed (`build-registry`: 8 styles, 94 items/style); `shadcn-dioxus-cli`: `56/56` passed (including real-JSON `cli_e2e` `src/` placement test).
- **Track S-Infra & Track S-Pages (`ui/shadcn-dioxus/site`, 73 pages / 520 modular demos)**:
  - `tailwindcss -i assets/input.css -o assets/tailwind.css` (`v4.1.13`): exited `0`.
  - `cargo test --manifest-path site/Cargo.toml`: exited `0`, `24/24` passed, `0` warnings in `shadcn-dioxus-site`.
  - `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown`: exited `0`.
  - `cargo check --manifest-path site/Cargo.toml --features native --bin shadcn-dioxus-site`: exited `0`.
  - `node --test worker/*.test.ts`: exited `0`, `39/39` passed.

### Live DOM Proof (`ego-browser` against `SHADCN_NO_SSG_CACHE=1 dx serve --web --addr 127.0.0.1 --port 8085`)
- **Phase 0 baseline**: `/docs/components/accordion` `code_block.rs` `h-10` terminal header measured `40px`, `CopyButton` `28px`, `topDelta: 6`, `bottomDelta: 6`, `overlapsBorderBottom: false`.
- **Desktop (`1280×800`, 16 representative pages across `/docs/rtl`, `/docs/components`, Waves S-P1..S-P8)**: `0` console/page errors, `0` nested `<button>`, `0px` horizontal overflow (`overflowPx: -15`). `/docs/components/sidebar` iframe `/view/nova/sidebar-07` rendered at `638×398`.
- **Mobile (`390×844`, 5 representative pages)**: `0` console/page errors, `0` nested `<button>`, `0px` horizontal overflow across `/docs/rtl`, `accordion`, `combobox`, `sidebar`, `button`.
- **Interactive `[runtime-proven]` checks**:
  - `Accordion`: RTL `LanguageSelector` switched `Arabic (العربية)` (`[dir="rtl"]` count `2`) -> `English` (`[dir="rtl"]` count `0`); `View Code` toggled `11` code blocks; untitled collapsible `Expand` + `Copy` top bar vertical center delta `0px` (`top: 1002, h: 28`).
  - `Combobox`: typing `"zzzzzz"` filtered options to `0`, mounted `[data-slot="combobox-empty"]` (`"No items found."`) with `3` `[data-empty]` nodes; clearing restored `5` options.
  - `Checkbox`: `4` indeterminate (`data-state="indeterminate"` / `aria-checked="mixed"`) nodes rendered across `25` checkboxes.
  - `Resizable`: panel groups rendered with explicit heights (`384×240`, `384×200`, `450×200`) and `1px` handles (`1×238`, `191×1`, `382×1`, `1×198`).
  - `Marker`: `4` `.shimmer` nodes with computed `animationName: "tw-shimmer"`.
  - `Dialog`: clicking `Open Dialog` opened `[role="dialog"]` / `[data-slot="dialog-content"]` (`data-state="open"`, `aria-expanded="true"`); pressing `Escape` closed it (`0` dialogs, `data-state="closed"`).
  - `Popover`: clicking `Open popover` opened `[data-slot="popover-content"]` (`data-state="open"`, `aria-expanded="true"`); pressing `Enter` closed it (`data-state="closed"`, `0` content nodes).
  - `Sonner` & `Toast`: root `<Toaster />` present and rendered `"Event has been created"` on trigger click; isolated `Toast` demo rendered `1` `[role="status"]` node.

### Read-Only Conformance Audit (`s-pages-audit`, Swarm `#113`)
- **Pages & Markdown Hygiene**: `73/73` component `.md` + `rtl.md` (`93` total `.md`), `verify-markdown.sh --require-frontmatter true` `74/74` PASS (`0` failed), `0` banned internal jargon hits.
- **Demo Parity**: `site/src/demos/mod.rs` has `1` `flat` entry (`"forms-demo"`) + `73` groups / `520` modular demos (`521` unique keys, `595` `.rs` files, `0` missing, `0` orphans, `0` `include_str!`); all `526` `<ComponentPreview>` tags (`525` demos + `1` `type="block"` `sidebar-07`) resolved with `0` missing and `0` unreferenced keys.
- **Zero Nested `<button>` Static Scan**: `0` violations across all `521` demo `.rs` files and `73` component `.md` files.
- **Decisions (`CP-DEC-01`..`CP-DEC-10`)**: All verified (`code-block` & `trace` cleanly deferred to Wave S-New).
