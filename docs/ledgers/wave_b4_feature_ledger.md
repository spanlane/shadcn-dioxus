# Wave B4 Exhaustive Feature Ledger: Rich Compound & D2 App-Shell Primitives (7 Components)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b4_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4P578R20R3Y6Q9F2T5K` (`Wave B4`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (catalog-wide; `[runtime-proven]` on Blitz Native for `calendar`, `command`, `combobox` multi-select chips, and `sidebar` via `tests/native_b4_test.rs` [3/3 passed]; verified via 146 workspace tests, dual-target `wasm32`/`native`, 62x8 `xtask build-registry`, `site/` 6/6 + `wasm32`, and read-only Conformance Audit with 1 Copy-Own test defect in `command.rs` resolved; decisions recorded in `docs/DECISION_LOG.md` `DEC-B4-01..05`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/apps/v4/registry/bases/radix/ui/{calendar,pagination,combobox,command,sidebar}.tsx`
- `ui/reference/shadcn-ui/apps/v4/content/docs/components/radix/date-picker.mdx`
- `ui/reference/shadcn-svelte/` (`calendar`, `range-calendar`, `date-picker`)
- `ui/monoxus/src/{calendar,range_calendar,pagination,combobox,command,date_picker,date_range_picker}`
- `ui/shadcn-dioxus/crates/registry/styles/style-{vega,nova,maia,lyra,mira,luma,sera,rhea}.css`
- Local substrate: `monoxus v0.2.3`, `dioxus 0.8.0-alpha.4`, `oxidase 0.4.11`, `blitz techton-main-v0.3.13`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.0 Shared Prerequisites (Task B4.1)
- **`crates/registry/Cargo.toml`**: Add `"Document"`, `"HtmlDocument"`, `"KeyboardEvent"` to `wasm32` `web-sys` features (`DEC-B4-03`).
- **`crates/registry/assets/shadcn.css`** & **`crates/registry/src/styles.rs`**: Add `@custom-variant data-empty (&:where([data-empty]:not([data-empty="false"])));` (`DEC-B4-01`) and update `styles.rs` unit test.
- **`crates/registry/src/icons.rs`**: Add Lucide v1.14.0 `Calendar` pure RSX SVG icon (`DEC-B4-02`) and update icon tests (`19 -> 20`).

### 1.1 Date & Navigation Depth-1/Depth-2 Components (4 Components, Task B4.1)
1. **`ui/calendar.rs`**: Wraps `monoxus::calendar::*`: `Calendar`, `CalendarCaptionLayout` (`Label`, `Dropdown`, `DropdownMonths`, `DropdownYears`), `CalendarHeader`, `CalendarHeading`, `CalendarPrevButton`, `CalendarNextButton`, `CalendarGrid`, `CalendarGridHead`, `CalendarGridBody`, `CalendarGridRow`, `CalendarHeadCell`, `CalendarCell`, `CalendarDay`, `CalendarMonthSelect`, `CalendarYearSelect`. Re-exports `CalendarDate`, `CalendarLocale`, `CalendarMode`, `MonthFormat`, `YearFormat`, `WeekdayFormat`, `Weekday`. Emits `.cn-calendar`, `.cn-calendar-caption`, `.cn-calendar-dropdown-root`, `.cn-calendar-caption-label` and presence selectors `data-[selected]:`, `data-[today]:`, `data-[outside-month]:`, `data-[disabled]:`, `data-[unavailable]:`. Defaults `disable_days_outside_month = false` and `weekday_format = WeekdayFormat::Short`.
2. **`ui/range_calendar.rs`**: Wraps `monoxus::range_calendar::*`: `RangeCalendar`, `RangeCalendarHeader`, `RangeCalendarHeading`, `RangeCalendarPrevButton`, `RangeCalendarNextButton`, `RangeCalendarGrid`, `RangeCalendarGridHead`, `RangeCalendarGridBody`, `RangeCalendarGridRow`, `RangeCalendarHeadCell`, `RangeCalendarCell`, `RangeCalendarDay`. Re-exports `DateRange`. Emits `.cn-calendar*` hooks and `data-[range-start]:`, `data-[range-end]:`, `data-[range-middle]:`, `data-[selection-start]:`, `data-[selection-end]:`, `data-[highlighted]:` presence styling.
3. **`ui/pagination.rs`** (`DEC-B4-05`): Full `shadcn-ui` compound API (`Pagination`, `PaginationContent`, `PaginationItem`, `PaginationLink`, `PaginationPrevious`, `PaginationNext`, `PaginationEllipsis`) backed by `button_variants`, `icons::{ChevronLeft, ChevronRight, MoreHorizontal}`, and `.cn-pagination-{content,ellipsis,previous,next}` hooks, plus `PaginationRoot` / `PaginationPage` / `PaginationPrevButton` / `PaginationNextButton` stateful wrappers over `monoxus::pagination`.
4. **`ui/date_picker.rs`** (`DEC-B4-02`): Composes `Popover` + `PopoverTrigger` (`child` -> `Button { variant: ButtonVariant::Outline, "data-empty": ... }` + `icons::Calendar`) + `PopoverContent` + `Calendar` (`DatePicker`) and `RangeCalendar` (`DateRangePicker`), with explicit deterministic `placeholder` / `default_placeholder` support (`DEC-B4-04`).

### 1.2 Combobox, Command & Sidebar Depth-2 Components (3 Components, Task B4.2 & B4.3)
5. **`ui/combobox.rs`** (`DEC-B4-01`, Task B4.2): Composes full 17-part API atop `monoxus::combobox::*` + `use_combobox_context()` + `ComboboxItemProps::render_children`: `Combobox`, `ComboboxValue`, `ComboboxTrigger`, `ComboboxClear`, `ComboboxInput` (integrating `InputGroup` / `InputGroupAddon` / `InputGroupButton` / `InputGroupInput`), `ComboboxContent` (preserving `FloatingContentChildProps`, `cn-menu-target cn-menu-translucent`, `--monoxus-combobox-*` sizing vars), `ComboboxList`, `ComboboxItem` (`Check` indicator + `data-selected` / `data-highlighted`), `ComboboxGroup`, `ComboboxLabel`, `ComboboxCollection`, `ComboboxEmpty` (`data-empty:`), `ComboboxSeparator`, `ComboboxChips`, `ComboboxChip` (with `ComboboxChipRemove` `icons::X` button), `ComboboxChipsInput`, `use_combobox_anchor`. Re-exports `ComboboxMode`, `ComboboxItemData`, `ComboboxSide`, `ComboboxAlign`.
6. **`ui/command.rs`** (`DEC-B4-01`, Task B4.2): Wraps `monoxus::command::*` + `Dialog`: `Command`, `CommandDialog` (composing `Dialog`, `DialogContent`, `DialogHeader`, `DialogTitle`, `DialogDescription` with `show_close_button`), `CommandInput` (leading `icons::Search` + `InputGroup`), `CommandList`, `CommandEmpty`, `CommandGroup` (styling `[&_[data-command-group-heading]]`), `CommandSeparator`, `CommandItem` (using `data-disabled:` & `data-selected:` + trailing `icons::Check` with `checked: bool` / `group-data-selected`), `CommandShortcut`.
7. **`ui/sidebar.rs`** (`DEC-B4-03` & `DEC-B4-04`, Task B4.3): Full 24-part App-Shell API (`SidebarProvider`, `Sidebar`, `SidebarTrigger` [`icons::PanelLeft` + `cn-rtl-flip`], `SidebarRail`, `SidebarInset`, `SidebarInput`, `SidebarHeader`, `SidebarFooter`, `SidebarSeparator`, `SidebarContent`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarGroupAction`, `SidebarGroupContent`, `SidebarMenu`, `SidebarMenuItem`, `SidebarMenuButton`, `SidebarMenuAction`, `SidebarMenuBadge`, `SidebarMenuSkeleton`, `SidebarMenuSub`, `SidebarMenuSubItem`, `SidebarMenuSubButton`, `use_sidebar`, `try_use_sidebar`, `SidebarContext`, `SidebarState`, `SidebarSide`, `SidebarVariant`, `SidebarCollapsible`, `SidebarMenuButtonVariant`, `SidebarMenuButtonSize`, `SidebarMenuSubButtonSize`, `sidebar_menu_button_variants`, and `SIDEBAR_*` constants):
   - `use_is_mobile()` switching to `Sheet` (`show_close_button: false`).
   - `wasm32` `document.cookie` persistence (safe no-op on SSR/Native).
   - Leak-free `wasm32` `window` `keydown` (`Cmd/Ctrl+B`) listener with `use_drop` cleanup + root `onkeydown` fallback for Blitz Native.
   - Deterministic `SidebarMenuSkeleton` widths (`SKELETON_WIDTHS`, default `"70%"`, ZERO `Math.random()`).
   - Blitz `:has()` fallback props (`SidebarProvider.has_inset`, `SidebarMenuButton.has_action`) and `child` render-prop polymorphism on all 5 `asChild` parts.
   - Conditional `<Tooltip>` wrapping on `SidebarMenuButton` only when collapsed on desktop.

### 1.3 Catalog Wiring, Site Demos & Docs (Task B4.4)
- Wire all 7 modules into `crates/registry/src/ui/mod.rs` (58 UI modules total) and `crates/registry/registry.json` (62 items total).
- Author 7 live interactive demos under `site/src/demos/` (`calendar_demo.rs`, `combobox_demo.rs`, `command_demo.rs`, `date_picker_demo.rs`, `pagination_demo.rs`, `range_calendar_demo.rs`, `sidebar_demo.rs` — 59 demos total, ALL date demos passing deterministic `CalendarDate::new(2026, 4, 15)` placeholder!).
- Author 7 markdown doc pages under `site/content/components/` (59 docs total, verified with `verify-markdown.sh`).

### 1.4 Verification, Live `AC-4` Proof & Conformance Audit (Task B4.5)
- Serialized `cargo test --workspace`, `wasm32-unknown-unknown`, `--features native --example playground`, `xtask build-registry --output site/public/r` (62 items x 8 styles), `site/` server tests + `wasm32` check.
- Live `AC-4` proof (`tests/native_b4_test.rs` via `blitz-test-harness` verifying `command`, `calendar`, and `combobox` presence `data-selected=""` + multi-select chips styling + `sidebar` toggle/shortcut/deterministic skeleton widths in real Blitz Stylo/Taffy!).
- Read-only `b4-auditor` (`gemini-4-neon-high`) Conformance Audit.

---

## 2. Explicit Scope Boundaries (Approved Divergences / Deferred)
- **Deterministic SSG `local_today`**: Tracked upstream in `monoxus` `01M8KSFY`; `shadcn-dioxus` mitigates immediately in all SSG demos via explicit `default_placeholder`.
- **Full catalog Web <-> Blitz Native parity sweep**: Deferred to Wave E (`01M8S8HX9`).

---

## 3. Verification & Proof Matrix
| Gate | Command / Tool | Pass Criterion |
|---|---|---|
| Workspace tests | `cargo test --workspace` | All unit + CLI E2E tests pass, 0 warnings |
| Dual-target WASM & Native | `cargo check` (`wasm32-unknown-unknown` & `--features native --example playground`) | Exit 0, 0 warnings |
| 8-style registry build | `cargo run -p xtask -- build-registry --output site/public/r` | 8 styles x 62 items/style, 0 leaked `cn-*` tokens |
| Site server + WASM | `cargo test --manifest-path site/Cargo.toml --features server` + `wasm32` check | All tests pass, exit 0 |
| Blitz Native `AC-4` test | `cargo test -p shadcn-dioxus --features native --test native_b4_test` | `command`/`calendar`/`combobox` `data-selected=""` + chips + `sidebar` pass |
| Conformance Audit | Read-only `b4-auditor` (`gemini-4-neon-high`) | PASS (0 blocking defects) |
