# Exhaustive Feature & Remediation Ledger: Phase 3 — Non-Overlay Component P0/P1 Fidelity Remediation

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/phase3_components_fidelity_ledger.md`  
**Workstream**: Non-overlay P0/P1 gaps (`N-P0-11`..`N-P0-15` + non-overlay P1s) uncovered by the 10-shard strengthened 73-component audit (`strengthened_73_component_audit_report.md`, Swarm `#173`–`#182`)  
**Truth State**: `[verified — complete]` *(Verified across `ui-sdk` 502/502 + 4/4 doctests [`c4a67ea`], `monoxus` 926/926 native `nextest` + `wasm32` [`dc3c191`], `shadcn-dioxus` `cli` 39/39 + `registry` 205/205 + `xtask` 12/12 + `build-registry` + `site` host 28/28 + `wasm32` + `worker` 39/39 + `native` binary, read-only Swarm audit `p3-code-audit` PASS, and live `ego-browser` Web proof across Calendar/RangeCalendar/DatePicker/ScrollArea/Carousel/Resizable/InputOTP/Card/Chart/DataTable/Progress/Attachment/ContextMenu)*  
**Reference Baselines**:
- `ui/reference/shadcn-ui` (`apps/v4/registry/bases/radix/ui/{calendar,card,alert,button,button-group,checkbox,switch,radio-group,slider,input-group,input-otp,native-select,field,pagination,resizable,carousel,chart,data-table,progress,tabs,sidebar,toggle-group,attachment}.tsx`, `packages/shadcn/src/tailwind.css`, `apps/v4/registry/styles/style-*.css`)
- `ui/reference/shadcn-svelte` (`docs/src/lib/registry/ui/{calendar,range-calendar,input-group}`)
- `ui/reference/radix-ui` (`packages/react/scroll-area/src/scroll-area.tsx`)
- `ui/reference/bits-ui` (`packages/bits-ui/src/lib/bits/{meter,date-field,time-field,calendar}`)
- Local Audit Report: `strengthened_73_component_audit_report.md` (Swarm `#173`–`#182`)

---

## 1. Locked Decisions & Explicit Divergences (Ratified)

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **P3-DEC-01** | Date & Calendar P0/P1 remediation + custom `Select` dropdown header (`N-P0-10` Option A, `N-P0-11`) | `shadcn-svelte` `calendar-day.svelte:18,25,27`, `range-calendar-day.svelte:14-21`, `calendar-month-select.svelte`; `shadcn-ui` `calendar.tsx:42-89,227-237`; `monoxus/src/{calendar,range_calendar,date_field,date_range_field}` | (a) Fix Tailwind v4 alphabetical cascade in `calendar.rs` & `range_calendar.rs`: gate `data-[today]:bg-accent data-[today]:text-accent-foreground` with `:not([data-selected])` (and omit `data-[selected]:bg-primary` on range middle days or scope to `:not([data-range-middle])` so middle days render `bg-muted`). (b) Replace Light-Mode invisible `data-[unavailable]:text-destructive-foreground` with `text-muted-foreground line-through`; switch permanent unfocused `data-[focused]:ring-[3px]` to real focus (`focus-visible:` / focus-tracked state); render per-month captions when `number_of_months > 1`. (c) **Option A (Ratified)**: Replace raw `<select>` inside `shadcn-dioxus` `Calendar`/`RangeCalendar` `caption_layout="dropdown"` headers with `shadcn-dioxus::Select` (defaulting to `MonthFormat::Short`, matching `shadcn-svelte`'s custom-select pattern) so dropdowns are consistently styled and fully interactive on both Web and Blitz Native (`NativeSelect` tracks Blitz `<select>` via `DioxusLabs/blitz#1321`). (d) `DatePicker` / `DateRangePicker`: forward `props.id` to the trigger `<button>` (fixing `<label for>`), preserve selected date's month on reopen instead of resetting to `default_placeholder`, and forward `dir` to the trigger `Button`. (e) `DateField` / `DateRangeField` / `TimeField` / `TimeRangeField`: use `aria-invalid:` `(0,2,0)` so focused invalid fields keep destructive ring/border, switch `focus_element_by_id` to `focus_element_sync_or_defer` (removing 1-frame typing drop), remove duplicate `data-disabled:opacity-50` from segment (eliminating `0.25` opacity), and align `demos/time_range_field/min_max.rs` with `validate` callback. |
| **P3-DEC-02** | ScrollArea RTL, Carousel layout measurement, Resizable, InputOTP & Form Controls (`N-P0-12`..`N-P0-15`) | `radix-ui` `scroll-area.tsx`; `shadcn-ui` `carousel.tsx:54-60`, `resizable.tsx:37`, `input-group.tsx:55-60`, `slider.tsx`, `style-*.css`; `ui-sdk/src/{scroll_area/state.rs,carousel/state.rs,pin_input/attrs.rs}` | (a) `ScrollArea`: fix vertical RTL (always map vertical axis in `[0, max_scroll]`) and horizontal RTL (`linear_scale((-max, 0), (0, max_thumb), ...)`), prevent `ScrollAreaType::Hover` `onpointerleave` from unmounting while `is_dragging`, and add `start_document_pointer_stream` / `pointer_up_observer` fallback for Native drag. (b) `Carousel`: wire live viewport & slide DOM measurement into `api.set_layout(...)` on mount/resize in `monoxus/src/carousel/components.rs` so `opts.align`, `max_scroll` clamping, fractional-basis slides (`basis-1/2`, `lg:basis-1/3`, vertical), and `is_slide_in_view` (`inert`/`aria-hidden`) operate from real layout. (c) `Resizable`: remove `h-full` from horizontal `ResizableHandle` (`resizable.rs:32`), reset `after:inset-y-0` on horizontal separators (`aria-[orientation=horizontal]:after:inset-y-auto`), remove duplicate `update_drag` call between `ResizablePanelGroup::onpointermove` and document pointer stream, and capture/release on the handle element. (d) `InputOTP`: set `z-index: 20;` on overlaid `<input>` (`ui-sdk/src/pin_input/attrs.rs:126`) and `pointer-events-none` on `InputOTPSlot` so clicking active slots (`z-10`) keeps focus on `<input>`. (e) Choice & Text controls: fix `radio-group` RTL dot centering across all 8 styles (`start-1/2 -translate-x-1/2 rtl:translate-x-1/2`), fix `checkbox`/`switch` choice-card double focus ring across all 8 styles (`group-has-[:focus-visible]/field-label:focus-visible:ring-0`), change `SliderThumb` `disabled:` to `data-disabled:`, add `closest("button")` guard + fallback DOM query for `[data-slot="input-group-control"]` in `InputGroupAddon`, mirror `dir` onto `NativeSelect` outer wrapper `<div>`, and add `data-disabled:pointer-events-none` on `FieldLabel`. |
| **P3-DEC-03** | Data, Navigation & Display Style-Parity P1 Remediation | `shadcn-ui` `card.tsx`, `alert.tsx`, `button.tsx`, `separator.tsx`, `empty.tsx`, `chart.tsx`, `pagination.tsx`, `sidebar.tsx`, `toggle-group.tsx`; `styles/style-*.css`; WAI-ARIA 1.2 `aria-sort` | (a) Remove legacy Blitz `:has()` utility overrides that break styles now that Blitz supports `:has()`: remove `has_footer` utility `pb-0` from `Card` (restoring bottom padding in 6 of 8 styles: `luma`, `maia`, `mira`, `rhea`, `sera`, `vega`), remove `has_icon` utility `gap-x-2.5` from `Alert`, and remove hardcoded `class: "size-6"` from `demos/empty/*`. (b) `Button`: add `aria-disabled:*` / `data-disabled:*` / `data-[pending]:*` visual/pointer states. (c) `ButtonGroupSeparator`: move `Separator` `bg-border` to `@layer base` `.cn-separator` (or allow `.cn-button-group-separator` `bg-input` to win). (d) `Pagination`: align stateful `PaginationPage` with `.cn-button-variant-outline` (preserving hover and style parity) and add `size` prop to `PaginationPrevious`/`PaginationNext` for `icons_only`. (e) `Tabs`: require `is_mounted` before emitting `aria-controls` on `TabsTrigger`. (f) `Sidebar`: preserve `data-slot="sidebar-menu-button"` when `tooltip: Some(...)` is passed, and add Native window resize listener to `hooks/use_mobile.rs`. (g) `ToggleGroup`: stop emitting unconditional inline `gap:` for `spacing <= 4` so consumer `class="gap-*"` overrides work. (h) `Chart`: position `ChartTooltip` relative to the inner chart plot wrapper (fixing `ChartLegend { align: Top }` offset), add `.cn-chart`, and replace raw `..props.attributes` spreads with `merge_props`. (i) `DataTable`: remove invalid `aria-sort` from `<Button>` (keep only on sortable `<th>`) and use `-me-3` on `DataTableAlign::Right` headers. (j) `Progress` & `Meter`: add visible indeterminate indicator animation on `Progress` (`value: None`) and component-owned RTL fill on both `Progress` and `Meter`. (k) `Toolbar`: add `.cn-toolbar*` style-map classes across all 8 styles and sync `current_tab_stop` on `onclick` in `ToolbarButton` & `ToolbarLink`. |
| **P3-DEC-04** | AI Components, `.shimmer` Parity & Site Chrome P1 Fixes | `shadcn-ui` `packages/shadcn/src/tailwind.css:548-581`, `bases/radix/ui/attachment.tsx:102`; `site/src/{components/{docs_copy_page.rs,copy_button.rs},demos/context_menu/*}` | (a) Update `.shimmer` in `shadcn.css` & `site/assets/input.css` to use `currentColor` + translucent highlight + `@property --shimmer-image` / `--shimmer-text-fill` (`inherits: false`) + `@utility shimmer-color-*`. (b) Add `group-data-[state=processing]/attachment:shimmer group-data-[state=uploading]/attachment:shimmer` to `ATTACHMENT_TITLE_BASE_CLASS`. (c) Read computed `row_gap` on Blitz Native in `crates/primitives/src/dom.rs:157-176` (`measure_content_block_padding_and_gap`). (d) Replace Blitz-blank `hidden pointer-fine:inline-block` in `site/src/demos/context_menu/*` with a default-visible label (`pointer-coarse:hidden` / `hidden pointer-coarse:inline-block`) so Native renders the trigger prompt. (e) Fix `docs_copy_page.rs` & `copy_button.rs`: use `futures_timer::Delay` for 2s copy-state reset on Native and wrap split buttons properly with `PopoverAnchor` (instead of empty `0x0` sibling) + fix mobile separator `peer-focus-visible`. |

---

## 2. Bounded Work Slices, Owned Files & Verification Assertions

### Slice P3.1 — Date & Calendar P0/P1 Remediation (`P3-DEC-01`)
- **Owned Files**:
  - `ui/monoxus/src/{calendar/runtime.rs,range_calendar/runtime.rs,date_field/runtime.rs,date_range_field/runtime.rs}`
  - `ui/shadcn-dioxus/crates/registry/src/ui/{calendar.rs,range_calendar.rs,date_picker.rs,date_field.rs,date_range_field.rs,time_field.rs,time_range_field.rs}`
  - `ui/shadcn-dioxus/site/src/demos/time_range_field/min_max.rs`
  - Unit & integration tests in `ui/monoxus` and `ui/shadcn-dioxus`
- **Failure-Mode Assertions**:
  - Selected `today` renders `bg-primary` (not `bg-accent`); `RangeCalendar` middle days render `bg-muted` (not solid `bg-primary`).
  - `Calendar` / `RangeCalendar` `caption_layout="dropdown"` renders interactive `Select` month/year pickers on both Web & Native; `number_of_months >= 2` labels every month.
  - `DatePicker` `<label for>` focuses trigger `<button>`, reopen shows selected month, and RTL trigger renders right-aligned.
  - Focused invalid `DateField`/`TimeField` retains destructive border/ring; disabled field opacity is `0.5` (not `0.25`); rapid digit typing advances segments without 1-frame drop.

### Slice P3.2 — ScrollArea, Carousel, Resizable, InputOTP & Form Controls (`P3-DEC-02`)
- **Owned Files**:
  - `ui/ui-sdk/src/{scroll_area/state.rs,pin_input/attrs.rs}`
  - `ui/monoxus/src/{scroll_area/{runtime.rs,components/{root.rs,scrollbar.rs,thumb.rs}},carousel/components.rs,resizable/{runtime.rs,components.rs}}`
  - `ui/shadcn-dioxus/crates/registry/src/ui/{resizable.rs,input_otp.rs,slider.rs,input_group.rs,native_select.rs,field.rs}`
  - `ui/shadcn-dioxus/crates/registry/styles/style-{vega,nova,maia,lyra,mira,sera,luma,rhea}.css` (`radio-group` RTL dot, `checkbox`/`switch` choice-card focus ring)
- **Failure-Mode Assertions**:
  - `ScrollArea` RTL vertical & horizontal thumbs track scroll offsets accurately and hover-drag never unmounts mid-drag.
  - `Carousel` calls `api.set_layout(...)`; `size`/`spacing`/`orientation` demos clamp cleanly at end with zero blank overscroll and visible slides never carry `inert`/`aria-hidden`.
  - `ResizableHandle` stretches to full height on auto-height horizontal groups; drag fires `update_drag` once per move.
  - Clicking an active `InputOTPSlot` keeps focus on `<input>`; `Slider` disabled thumb blocks hover/active rings; `InputGroupAddon` button clicks do not steal focus; `NativeSelect` RTL chevron sits on inline-end without overlapping text.

### Slice P3.3 — Data, Navigation & Display Style-Parity P1s (`P3-DEC-03`)
- **Owned Files**:
  - `ui/monoxus/src/{tabs/runtime.rs,toolbar/components/{button.rs,link.rs}}`
  - `ui/shadcn-dioxus/crates/registry/src/hooks/use_mobile.rs`
  - `ui/shadcn-dioxus/crates/registry/src/ui/{card.rs,alert.rs,button.rs,button_group.rs,separator.rs,pagination.rs,sidebar.rs,toggle_group.rs,chart.rs,data_table.rs,progress.rs,meter.rs,toolbar.rs}`
  - `ui/shadcn-dioxus/crates/registry/styles/style-{vega,nova,maia,lyra,mira,sera,luma,rhea}.css` (`.cn-separator`, `.cn-toolbar*`)
  - `ui/shadcn-dioxus/site/src/demos/{empty/*,pagination/icons_only.rs}`
- **Failure-Mode Assertions**:
  - `Card` retains bottom padding in `luma`/`vega`/`maia`/`mira`/`rhea`/`sera`; `Alert` honors per-style `has-[>svg]:gap-x-*`; `ButtonGroupSeparator` uses `bg-input`.
  - Disabled anchor & pending `Button` dim and disable pointer interaction; `Tabs` trigger-only demos emit zero dangling `aria-controls`; `SidebarMenuButton` with tooltip retains `data-slot="sidebar-menu-button"`.
  - `ChartTooltip` aligns accurately with `ChartLegend { align: Top }`; `DataTable` emits `aria-sort` only on sortable `<th>`; `Progress` renders indeterminate motion and RTL fill on both `Progress` & `Meter`.

### Slice P3.4 — AI Components, `.shimmer` & Site Chrome (`P3-DEC-04`) + Registry/CSS Rebuild
- **Owned Files**:
  - `ui/shadcn-dioxus/crates/registry/assets/shadcn.css` & `ui/shadcn-dioxus/site/assets/input.css` (`.shimmer` `currentColor` + `@property`)
  - `ui/shadcn-dioxus/crates/registry/src/ui/attachment.rs`
  - `ui/shadcn-dioxus/crates/primitives/src/dom.rs` (Native `row_gap` measurement)
  - `ui/shadcn-dioxus/site/src/demos/context_menu/*.rs`
  - `ui/shadcn-dioxus/site/src/components/{docs_copy_page.rs,copy_button.rs}`
  - `xtask build-registry` + per-style Tailwind CSS rebuild
- **Failure-Mode Assertions**:
  - `.shimmer` renders bright highlight over `currentColor` on both light and dark/primary surfaces without leaking `.shimmer-none`; `Attachment` processing/uploading titles shimmer.
  - `ContextMenu` triggers display prompt text on Blitz Native; `CopyButton` resets after 2s on Native; mobile `DocsCopyPage` `Popover` anchors to full split-button width.

### Slice P3.5 — Full Test Suite, Live Web (`ego-browser`) & Native Proof + Read-Only Audit
- Run `ui/ui-sdk/scripts/verify.sh`, `ui/monoxus/scripts/verify.sh`, `ui/shadcn-dioxus` full workspace tests (`registry`, `primitives`, `xtask`, `cli`, `site` host + `wasm32` + `native` + `worker`).
- Run live `ego-browser` visual/DOM/interaction proof covering `calendar`, `range-calendar`, `date-picker`, `scroll-area` (RTL), `carousel` (`size`), `resizable`, `input-otp`, `card` (`luma` & `nova`), `chart`, `data-table`, `progress`, `marker`, `attachment`, `context-menu`.
- Rebuild & relaunch live Web & Native apps; run read-only Swarm conformance audit and update Truth State to `[verified — complete]`.

---

## 3. Deferred Backlog (P2 Polish — Tracked Separately)
- The 75 P2 hygiene/polish items recorded in `strengthened_73_component_audit_report.md` (Swarm `#173`–`#182`) remain outside Phase 1–3 blocking scope unless selectively pulled in when editing the same file.
