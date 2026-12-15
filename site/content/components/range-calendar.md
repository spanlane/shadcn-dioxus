---
title: Range Calendar
description: A calendar component that allows users to select a contiguous range of dates.
section: Components
order: 295
links:
  doc: monoxus:range-calendar
  api: monoxus:range-calendar#api-reference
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
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar};
```

```rust showLineNumbers
let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
let mut range = use_signal(|| {
    DateRange::new(
        CalendarDate::new(2026, 4, 10),
        CalendarDate::new(2026, 4, 18),
    )
});

rsx! {
    RangeCalendar::Root {
        class: "rounded-lg border shadow-sm",
        today: Some(today),
        default_placeholder: Some(today),
        value: Some(range()),
        on_value_change: move |next| range.set(next),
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
