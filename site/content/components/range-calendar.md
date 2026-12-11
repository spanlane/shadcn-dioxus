---
title: Range Calendar
description: A calendar component that allows users to select a contiguous range of dates.
section: Components
order: 295
---

<ComponentPreview name="range-calendar-demo" description="Interactive date-range calendar with range highlight states." />

<Callout variant="note" icon="info" title="Dedicated Range Calendar">
`RangeCalendar` is a dedicated date-range primitive (`shadcn-dioxus add range-calendar`) sharing pure-Rust `CalendarDate` and `CalendarLocale` types with `Calendar` and `DateRangePicker`.
</Callout>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add range-calendar
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Ensure the peer UI components `button` and `calendar` are installed:</Step>

```bash
shadcn-dioxus add button calendar
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="range-calendar" title="src/components/ui/range_calendar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn Example() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 10),
            CalendarDate::new(2026, 4, 18),
        )
    });

    rsx! {
        RangeCalendar {
            class: "rounded-lg border shadow-sm",
            today: Some(today),
            default_placeholder: Some(today),
            value: Some(range()),
            on_value_change: move |next| range.set(next),
        }
    }
}
```

Pass `today` and `default_placeholder` when you want deterministic server-rendered output pinned to a known reference date.

## Composition

When neither `children` nor `render_children` is passed, `RangeCalendar` automatically renders a complete styled layout. For custom layouts, compose the exported parts directly:

```text
RangeCalendar
├── RangeCalendarHeader
│   ├── RangeCalendarPrevButton
│   ├── RangeCalendarHeading (or CalendarMonthSelect + CalendarYearSelect)
│   └── RangeCalendarNextButton
└── RangeCalendarGrid
    ├── RangeCalendarGridHead
    │   └── RangeCalendarGridRow
    │       └── RangeCalendarHeadCell
    └── RangeCalendarGridBody
        └── RangeCalendarGridRow
            └── RangeCalendarCell
                └── RangeCalendarDay
```

## Controlled

Bind `value: Some(range())` and `on_value_change` to synchronize the calendar with presets or external controls.

<ComponentPreview name="range-calendar-controlled" />

## Min and Max Days

Use `min_days` and `max_days` to constrain the allowed span length of a selected range.

<ComponentPreview name="range-calendar-min-max" />

## Multiple Months

Combine `number_of_months: 2`, `paged_navigation: true`, and `caption_layout: CalendarCaptionLayout::Dropdown` for side-by-side multi-month range selection.

<ComponentPreview name="range-calendar-multiple-months" previewClassName="p-4 md:p-8" />

## Localization

Pass `locale: Some(CalendarLocale::EnUs | EnGb | KoKr | Iso | Custom(...))` to localize month names, weekday headers, and week-start days in pure Rust.

<ComponentPreview name="range-calendar-locale" />

## Disabled Dates

Combine `is_date_disabled`, `exclude_disabled: true`, `min_value`, and `max_value` to prevent ranges from spanning unavailable or out-of-bounds dates.

<ComponentPreview name="range-calendar-disabled-dates" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="range-calendar-rtl" direction="rtl" />

## API Reference

### RangeCalendar

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` / `default_value` | `Option<DateRange>` | `None` | Controlled or initial selected date range (`start`, `end`). |
| `on_value_change` | `Option<EventHandler<DateRange>>` | `None` | Fired whenever either endpoint of the range updates. |
| `on_range_select` | `Option<EventHandler<DateRange>>` | `None` | Fired when both start and end dates are committed. |
| `min_days` / `max_days` | `Option<usize>` | `None` | Minimum and maximum inclusive number of days allowed in a range. |
| `exclude_disabled` | `bool` | `false` | Resets the range automatically if a disabled date falls between start and end. |
| `placeholder` / `default_placeholder` | `Option<CalendarDate>` | `None` | Controlled or initial visible month. |
| `today` | `Option<CalendarDate>` | `None` | Explicit reference date for deterministic SSR/SSG highlighting. |
| `min_value` / `max_value` | `Option<CalendarDate>` | `None` | Inclusive lower and upper selectable date bounds. |
| `number_of_months` | `usize` | `1` | Number of consecutive months displayed side by side. |
| `paged_navigation` | `bool` | `false` | Advances navigation by `number_of_months` instead of a single month. |
| `caption_layout` | `CalendarCaptionLayout` | `Label` | Header navigation style (`Label`, `Dropdown`, `DropdownMonths`, or `DropdownYears`). |
| `locale` | `Option<CalendarLocale>` | `EnUs` | Pure-Rust localization table for months, weekdays, and announcements. |
| `week_starts_on` | `Option<Weekday>` | Locale default | Overrides the first weekday column. |
| `is_date_disabled` / `is_date_unavailable` | `Option<Callback<CalendarDate, bool>>` | `None` | Per-date predicates marking specific days disabled or unavailable. |
| `disabled` / `read_only` | `bool` | `false` | Disables interaction or prevents selection changes while keeping navigation active. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading and keyboard direction (`Ltr` or `Rtl`). |

### Subcomponents

| Component | Key Props | Description |
| --- | --- | --- |
| `RangeCalendarHeader` | `class`, `child` | Header container aligning navigation buttons and caption. |
| `RangeCalendarHeading` | `class`, `child` | Localized visible month/year heading. |
| `RangeCalendarPrevButton` / `RangeCalendarNextButton` | `variant`, `class`, `child` | Month navigation buttons with RTL-aware chevron icons. |
| `RangeCalendarGrid` | `month_idx`, `class` | Semantic month grid (`role="grid"`). |
| `RangeCalendarCell` | `date`, `month`, `class` | Table cell exposing range endpoint and midpoint states. |
| `RangeCalendarDay` | `render_children`, `class`, `child` | Interactive day button with keyboard focus and selection feedback. |

## Accessibility

- Implements WAI-ARIA `grid`, `row`, and `gridcell` semantics with `aria-selected`, `aria-disabled`, and live-region range selection announcements.
- Supports full roving keyboard navigation: `ArrowLeft`, `ArrowRight`, `ArrowUp`, and `ArrowDown` move across days; `PageUp` and `PageDown` switch months (`Shift+PageUp`/`Shift+PageDown` switch years); `Home` and `End` jump to week boundaries; `Enter` and `Space` anchor or complete the range.
- Automatically reverses horizontal arrow keys and navigation chevrons in `dir="rtl"`.
