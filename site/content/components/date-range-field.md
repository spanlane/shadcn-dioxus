---
title: Date Range Field
description: A segmented start-and-end date input with coordinated range validation and keyboard segment navigation.
section: Components
order: 320
---

<ComponentPreview name="date-range-field-demo" description="Interactive segmented date range field with start and end inputs." />

> **Note:** `DateRangeField` is a Monoxus-native registry extension (`shadcn-dioxus add date-range-field`) styled with Tailwind v4 semantic tokens aligned with `Input` so it adapts across all registry styles.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add date-range-field
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="date-range-field" title="src/components/ui/date_range_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass deterministic start and end dates (such as `CalendarDate::new(2026, 4, 15)` and `CalendarDate::new(2026, 4, 20)`) when rendering under SSG or SSR so server and client hydration match.

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarDate, DateRangeField, DateRangeFieldEndInput, DateRangeFieldLabel,
    DateRangeFieldStartInput, DateValue, DateValueRange,
};

#[component]
pub fn Example() -> Element {
    let initial = DateValueRange::new(
        CalendarDate::new(2026, 4, 15).map(DateValue::Date),
        CalendarDate::new(2026, 4, 20).map(DateValue::Date),
    );

    rsx! {
        DateRangeField {
            default_value: Some(initial),
            DateRangeFieldLabel { "Trip dates" }
            div { class: "flex items-center gap-2",
                DateRangeFieldStartInput {}
                span { class: "text-muted-foreground", "–" }
                DateRangeFieldEndInput {}
            }
        }
    }
}
```

## Parts & Props

- `DateRangeField`: Root group container (`data-slot="date-range-field"`, `role="group"`) wrapping `monoxus::date_range_field::DateRangeFieldRoot`. Accepts `value` / `default_value` / `on_value_change` (`DateValueRange`), `start_value` / `on_start_value_change`, `end_value` / `on_end_value_change`, `placeholder` / `default_placeholder`, `granularity`, `hour_cycle`, `locale`, `hide_time_zone`, `min_value`, `max_value`, `disabled`, `read_only`, `required`, `read_only_segments`, `is_date_unavailable`, `validate`, `on_invalid`, `error_message_id`, `dir`, `child`, and `children`.
- `DateRangeFieldLabel`: Accessible label (`data-slot="date-range-field-label"`); clicking focuses the first interactive segment.
- `DateRangeFieldInput`: Endpoint input (`data-slot="date-range-field-input"`) requiring `kind: RangeFieldInputKind` (`Start` or `End`). Auto-renders styled `DateRangeFieldSegment`s when `children` and `render_children` are omitted.
- `DateRangeFieldStartInput` / `DateRangeFieldEndInput`: Convenience wrappers around `DateRangeFieldInput` pre-bound to `RangeFieldInputKind::Start` and `RangeFieldInputKind::End`.
- `DateRangeFieldSegment`: Individual spinbutton or literal segment (`data-slot="date-range-field-segment"`). Requires `part: SegmentKind`; accepts `index: Option<usize>`, `id`, `class`, `style`, `child`, and `children`.

## Accessibility

`DateRangeField` wraps `monoxus::date_range_field` primitives with `role="group"` on the root and `role="spinbutton"` on each editable segment across both endpoints, supporting keyboard stepping, cross-endpoint focus movement, and invalid range state reflection (`data-invalid`).
