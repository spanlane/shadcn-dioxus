---
title: Date Picker
description: A date picker component with single-date and range-picker popovers.
section: Components
order: 285
---

<ComponentPreview
  name="date-picker-demo"
  description="Popover-backed date picker with accessible calendar selection."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add date-picker
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the peer UI components `popover`, `button`, `calendar`, and `range-calendar` if you have not already.</Step>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="date-picker" title="src/components/ui/date_picker.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

### Single Date Picker

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker};

#[component]
pub fn Example() -> Element {
    let mut date = use_signal(|| CalendarDate::new(2026, 4, 15));

    rsx! {
        DatePicker {
            default_placeholder: CalendarDate::new(2026, 4, 15),
            value: Some(date()),
            on_value_change: move |next| date.set(next),
            placeholder_text: "Pick a date",
        }
    }
}
```

### Date Range Picker

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, DateRangePicker};

#[component]
pub fn RangeExample() -> Element {
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 10),
            CalendarDate::new(2026, 4, 24),
        )
    });

    rsx! {
        DateRangePicker {
            default_placeholder: CalendarDate::new(2026, 4, 10),
            value: Some(range()),
            on_value_change: move |next| range.set(next),
            number_of_months: 2,
        }
    }
}
```

## Composition

`DatePicker` and `DateRangePicker` are ready-to-use wrappers built from `Popover`, `Button`, and `Calendar` / `RangeCalendar`. You can use them directly or compose the underlying primitives for custom layouts such as input-group triggers:

```text
DatePicker / DateRangePicker
└── Popover
    ├── PopoverTrigger -> Button
    └── PopoverContent
        └── Calendar / RangeCalendar
```

## Basic

Pair `DatePicker` with `Field` and `FieldLabel` for standard forms.

<ComponentPreview name="date-picker-basic" />

## Range Picker

Use `DateRangePicker` to select a start and end date across two visible months.

<ComponentPreview name="date-picker-range" />

## Date of Birth

Enable `caption_layout: CalendarCaptionLayout::Dropdown` for fast month and year jumps.

<ComponentPreview name="date-picker-dob" />

## Input

Combine `InputGroup`, `InputGroupInput`, `Popover`, and `Calendar` so users can type a date directly or pick from the calendar popover.

<ComponentPreview name="date-picker-input" />

## Time Picker

Place `DatePicker` alongside a time `Input` inside a horizontal `FieldGroup`.

<ComponentPreview name="date-picker-time" />

## Natural Language Picker

Parse expressions like `today`, `tomorrow`, `in 2 days`, or `next week` alongside an interactive `Calendar` popover.

<ComponentPreview name="date-picker-natural-language" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="date-picker-rtl" direction="rtl" />

## API Reference

### DatePicker

| Prop | Type | Default | Description |
|---|---|---|---|
| `value` | `Option<Option<CalendarDate>>` | `None` | Controlled selected date. |
| `default_value` | `Option<CalendarDate>` | `None` | Initial uncontrolled date. |
| `on_value_change` | `Option<EventHandler<Option<CalendarDate>>>` | `None` | Fired when the selected date changes. |
| `placeholder` / `default_placeholder` | `Option<CalendarDate>` | `None` | Initial visible calendar month. |
| `placeholder_text` | `String` | `"Pick a date"` | Trigger label displayed when no date is selected. |
| `open` / `default_open` / `on_open_change` | `bool` | `false` | Controls popover open state. |
| `close_on_select` | `bool` | `true` | Automatically closes the popover after selecting a date. |
| `caption_layout` | `CalendarCaptionLayout` | `Label` | Caption style (`Label`, `Dropdown`, `DropdownMonths`, `DropdownYears`). |
| `min_value` / `max_value` | `Option<CalendarDate>` | `None` | Inclusive selectable date bounds. |
| `locale` | `Option<CalendarLocale>` | `EnUs` | Controls date label and calendar month/weekday localization. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`). |
| `today` | `Option<CalendarDate>` | `None` | Explicit reference date for deterministic SSR/SSG rendering. |
| `align` | `PopoverAlign` | `Start` | Horizontal alignment of the calendar popover. |
| `disabled` | `bool` | `false` | Disables trigger interaction and calendar selection. |

### DateRangePicker

| Prop | Type | Default | Description |
|---|---|---|---|
| `value` / `default_value` | `Option<DateRange>` | `None` | Controlled or initial date range. |
| `on_value_change` | `Option<EventHandler<DateRange>>` | `None` | Fired when either endpoint of the range changes. |
| `placeholder_text` | `String` | `"Pick a date range"` | Trigger label displayed when the range is empty. |
| `number_of_months` | `usize` | `2` | Number of side-by-side months rendered in `RangeCalendar`. |
| `close_on_select` | `bool` | `false` | Closes the popover automatically once both start and end dates are picked. |

## Accessibility

`DatePicker` and `DateRangePicker` compose `Popover`, `Button`, `Calendar`, and `RangeCalendar` to provide WAI-ARIA dialog and calendar grid semantics, roving day focus, and `Escape` / outside-click dismissal. When no date is selected, the trigger sets `data-empty="true"` for muted placeholder styling and omits `data-empty` once a value is chosen.
