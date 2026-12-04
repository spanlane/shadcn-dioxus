---
title: Time Range Field
description: A segmented start-and-end wall-clock time input with coordinated range validation and keyboard segment navigation.
section: Components
order: 330
---

<ComponentPreview name="time-range-field-demo" description="Interactive segmented time range field with start and end inputs." />

> **Note:** `TimeRangeField` is a Monoxus-native registry extension (`shadcn-dioxus add time-range-field`) styled with Tailwind v4 semantic tokens aligned with `Input` so it adapts across all registry styles.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add time-range-field
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="time-range-field" title="src/components/ui/time_range_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass deterministic start and end times (such as `CalendarTime::new(9, 30, 0, 0)` and `CalendarTime::new(17, 0, 0, 0)`) when rendering under SSG or SSR so server and client hydration match.

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarTime, TimeRange, TimeRangeField, TimeRangeFieldEndInput, TimeRangeFieldLabel,
    TimeRangeFieldStartInput, TimeValue,
};

#[component]
pub fn Example() -> Element {
    let initial = TimeRange::new(
        CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time),
        CalendarTime::new(17, 0, 0, 0).map(TimeValue::Time),
    );

    rsx! {
        TimeRangeField {
            default_value: Some(initial),
            TimeRangeFieldLabel { "Office hours" }
            div { class: "flex items-center gap-2",
                TimeRangeFieldStartInput {}
                span { class: "text-muted-foreground", "–" }
                TimeRangeFieldEndInput {}
            }
        }
    }
}
```

## Parts & Props

- `TimeRangeField`: Root group container (`data-slot="time-range-field"`, `role="group"`) wrapping `monoxus::time_range_field::TimeRangeFieldRoot`. Accepts `value` / `default_value` / `on_value_change` (`TimeRange`), `start_value` / `on_start_value_change`, `end_value` / `on_end_value_change`, `placeholder` / `default_placeholder`, `granularity: TimeGranularity`, `hour_cycle: Option<HourCycle>`, `locale`, `min_value`, `max_value`, `disabled`, `read_only`, `required`, `read_only_segments`, `validate`, `on_invalid`, `error_message_id`, `dir`, `child`, and `children`.
- `TimeRangeFieldLabel`: Accessible label (`data-slot="time-range-field-label"`); clicking focuses the first interactive segment.
- `TimeRangeFieldInput`: Endpoint input (`data-slot="time-range-field-input"`) requiring `kind: RangeFieldInputKind` (`Start` or `End`). Auto-renders styled `TimeRangeFieldSegment`s when `children` and `render_children` are omitted.
- `TimeRangeFieldStartInput` / `TimeRangeFieldEndInput`: Convenience wrappers around `TimeRangeFieldInput` pre-bound to `RangeFieldInputKind::Start` and `RangeFieldInputKind::End`.
- `TimeRangeFieldSegment`: Individual spinbutton or literal segment (`data-slot="time-range-field-segment"`). Requires `part: SegmentKind`; accepts `index: Option<usize>`, `id`, `class`, `style`, `child`, and `children`.

## Accessibility

`TimeRangeField` wraps `monoxus::time_range_field` primitives with `role="group"` on the root and `role="spinbutton"` on each editable segment across both endpoints, supporting keyboard stepping, AM/PM toggling, cross-endpoint focus movement, and invalid range state reflection (`data-invalid`).
