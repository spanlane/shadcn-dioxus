---
title: Calendar
description: A calendar component that allows users to select a date or a range of dates.
section: Components
order: 270
---

<ComponentPreview name="calendar-demo" previewClassName="h-96" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add calendar
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Add the `Button` component to your project.</Step>

`Calendar` uses `Button` styles for its month navigation controls. Make sure `button` is installed in your project.

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="calendar" title="src/components/ui/calendar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarDate};

#[component]
pub fn Example() -> Element {
    let today = CalendarDate::from_ymd_clamped(2026, 4, 15);
    let mut selected = use_signal(|| Some(today));

    rsx! {
        Calendar {
            class: "rounded-lg border",
            today: Some(today),
            default_placeholder: Some(today),
            value: Some(selected()),
            on_value_change: move |next| selected.set(next),
        }
    }
}
```

When rendering under SSR or static site generation, pass an explicit `today` and `default_placeholder` when you want deterministic initial month rendering, or omit `today` to sync to the client's local date after hydration without mismatch.

## Date Picker

You can combine `Calendar` with a popover and trigger to build a date picker. See the [Date Picker](/docs/components/date-picker) and [Range Calendar](/docs/components/range-calendar) pages for dedicated examples.

## Basic

A minimal single-date calendar styled with `rounded-lg border`.

<ComponentPreview name="calendar-basic" previewClassName="h-96" />

## Range Calendar

Use `RangeCalendar` with `number_of_months: 2` for multi-month date range selection.

<ComponentPreview name="calendar-range" previewClassName="h-[36rem] md:h-96" />

## Month and Year Selector

Set `caption_layout: CalendarCaptionLayout::Dropdown` to display interactive month and year dropdown controls.

<ComponentPreview name="calendar-dropdown" previewClassName="h-96" />

## Presets

Pair `Calendar` with quick-select preset buttons by controlling both `value` and `placeholder`.

<ComponentPreview name="calendar-presets" previewClassName="h-[600px]" />

## Date and Time Picker

Combine `Calendar` inside a `Card` with time inputs in `CardFooter`.

<ComponentPreview name="calendar-date-time" previewClassName="h-[600px]" />

## Booked Dates

Pass `is_date_unavailable` to mark unavailable or already-booked dates with line-through styling while preventing selection.

<ComponentPreview name="calendar-booked-dates" previewClassName="h-96" />

## Custom Cell Size

Customize cell dimensions with the `--cell-size` CSS variable and use `render_children` to display custom day content such as nightly pricing.

<ComponentPreview name="calendar-custom-cell-size" previewClassName="h-[520px]" />

```rust showLineNumbers
Calendar {
    class: "rounded-lg border [--cell-size:--spacing(11)] md:[--cell-size:--spacing(12)]",
}
```

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl). Pass `dir: Some(Direction::Rtl)` alongside a localized `CalendarLocale` to mirror navigation and translate month and weekday headings.

<ComponentPreview name="calendar-rtl" direction="rtl" previewClassName="h-96" />

## API Reference

### Calendar

| Prop | Type | Default |
| --- | --- | --- |
| `mode` | `CalendarMode` (`Single`, `Multiple`) | `CalendarMode::Single` |
| `caption_layout` | `CalendarCaptionLayout` (`Label`, `Dropdown`, `DropdownMonths`, `DropdownYears`) | `CalendarCaptionLayout::Label` |
| `button_variant` | `ButtonVariant` | `ButtonVariant::Ghost` |
| `value` | `Option<Option<CalendarDate>>` | `None` |
| `default_value` | `Option<CalendarDate>` | `None` |
| `on_value_change` | `Option<EventHandler<Option<CalendarDate>>>` | `None` |
| `placeholder` | `Option<CalendarDate>` | `None` |
| `default_placeholder` | `Option<CalendarDate>` | `None` |
| `today` | `Option<CalendarDate>` | `None` |
| `on_placeholder_change` | `Option<EventHandler<CalendarDate>>` | `None` |
| `number_of_months` | `usize` | `1` |
| `fixed_weeks` | `bool` | `false` |
| `locale` | `Option<CalendarLocale>` | `None` |
| `dir` | `Option<Direction>` | `None` |
| `is_date_disabled` | `Option<Callback<CalendarDate, bool>>` | `None` |
| `is_date_unavailable` | `Option<Callback<CalendarDate, bool>>` | `None` |
| `render_children` | `Option<Callback<CalendarSnapshot, Element>>` | `None` |

## Accessibility

- Exposes WAI-ARIA `grid`, `row`, and `gridcell` semantics with `aria-selected` and `aria-disabled` states.
- Supports full keyboard navigation with `ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `PageUp`, `PageDown`, `Home`, `End`, `Enter`, and `Space`.
- Automatically adapts navigation direction and weekday column order in RTL layouts.
