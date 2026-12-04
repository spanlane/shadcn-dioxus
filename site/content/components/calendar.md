---
title: Calendar
description: A date field component that allows users to enter and edit date values.
section: Components
order: 270
---

<ComponentPreview name="calendar-demo" description="Interactive single-date calendar with deterministic month placeholder and caption controls." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="calendar" title="src/components/ui/calendar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass an explicit `default_placeholder` (such as `CalendarDate::new(2026, 4, 15)`) when rendering under SSG or SSR so server and client hydration share the same initial month (tracked upstream in `monoxus` `01M8KSFY`).

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Calendar, CalendarCaptionLayout, CalendarDate};

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| CalendarDate::new(2026, 4, 15));

    rsx! {
        Calendar {
            class: "rounded-md border shadow-sm",
            default_placeholder: CalendarDate::new(2026, 4, 15),
            caption_layout: CalendarCaptionLayout::Label,
            value: selected(),
            on_value_change: move |next| selected.set(next),
        }
    }
}
```

## Accessibility

`Calendar` wraps `monoxus::calendar` primitives with WAI-ARIA `grid`, `row`, and `gridcell` semantics, `aria-selected`, `aria-disabled`, and roving keyboard navigation (`ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `PageUp`, `PageDown`, `Home`, `End`, `Enter`, and `Space`). Selected day buttons emit presence attributes (`data-selected=""`, `data-today=""`, `data-outside-month=""`, `data-disabled=""`, `data-unavailable=""`) matched via Tailwind presence variants for consistent dual-host styling across Web and Blitz Native.
