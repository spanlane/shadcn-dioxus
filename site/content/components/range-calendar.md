---
title: Range Calendar
description: A calendar component that allows users to select a contiguous range of dates.
section: Components
order: 295
---

<ComponentPreview name="range-calendar-demo" description="Interactive date-range calendar with deterministic month placeholder and range highlight states." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="range-calendar" title="src/components/ui/range_calendar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass an explicit `default_placeholder` (such as `CalendarDate::new(2026, 4, 15)`) when rendering under SSG or SSR so server and client hydration share the same initial month (tracked upstream in `monoxus` `01M8KSFY`).

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateRange, RangeCalendar};

#[component]
pub fn Example() -> Element {
    let mut range = use_signal(|| {
        DateRange::new(
            CalendarDate::new(2026, 4, 10),
            CalendarDate::new(2026, 4, 18),
        )
    });

    rsx! {
        RangeCalendar {
            class: "rounded-md border shadow-sm",
            default_placeholder: CalendarDate::new(2026, 4, 15),
            value: range(),
            on_value_change: move |next| range.set(next),
        }
    }
}
```

## Accessibility

`RangeCalendar` wraps `monoxus::range_calendar` primitives with WAI-ARIA `grid`, `row`, and `gridcell` semantics, `aria-selected`, and roving keyboard navigation (`ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `PageUp`, `PageDown`, `Home`, `End`, `Enter`, and `Space`). Range cells emit presence attributes (`data-selected=""`, `data-range-start=""`, `data-range-end=""`, `data-range-middle=""`, `data-selection-start=""`, `data-selection-end=""`, and `data-highlighted=""`) for consistent dual-host styling across Web and Blitz Native.
