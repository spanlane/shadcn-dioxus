---
title: Date Picker
description: A date picker component with single-date and range-picker popovers.
section: Components
order: 285
---

<ComponentPreview name="date-picker-demo" description="Popover-backed date picker and date range picker with deterministic calendar placeholder." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="date-picker" title="src/components/ui/date_picker.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass an explicit `default_placeholder` (such as `CalendarDate::new(2026, 4, 15)`) when rendering under SSG or SSR so server and client hydration share the same initial month (tracked upstream in `monoxus` `01M8KSFY`).

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DatePicker};

#[component]
pub fn Example() -> Element {
    let mut date = use_signal(|| CalendarDate::new(2026, 4, 15));

    rsx! {
        DatePicker {
            default_placeholder: CalendarDate::new(2026, 4, 15),
            value: date(),
            on_value_change: move |next| date.set(next),
            placeholder_text: "Pick a date",
        }
    }
}
```

## Accessibility

`DatePicker` and `DateRangePicker` compose `Popover`, `Button`, `Calendar`, and `RangeCalendar` to provide WAI-ARIA dialog/grid semantics, focus management, and keyboard dismissal (`Escape`). The trigger button emits `data-empty=""` when no date is selected and calendar day cells emit `data-selected=""` presence attributes for consistent dual-host styling across Web and Blitz Native.
