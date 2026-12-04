---
title: Date Field
description: A segmented date and date-time input that supports keyboard spinbutton editing, locale formatting, and validation.
section: Components
order: 315
---

<ComponentPreview name="date-field-demo" description="Interactive segmented date field with deterministic default value and keyboard navigation." />

> **Note:** `DateField` is a Monoxus-native registry extension (`shadcn-dioxus add date-field`) styled with Tailwind v4 semantic tokens aligned with `Input` so it adapts across all registry styles.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add date-field
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="date-field" title="src/components/ui/date_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass a deterministic `default_value` or `default_placeholder` (such as `CalendarDate::new(2026, 4, 15)`) when rendering under SSG or SSR so server and client hydration match.

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateField, DateFieldInput, DateFieldLabel, DateValue};

#[component]
pub fn Example() -> Element {
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);

    rsx! {
        DateField {
            default_value: initial,
            DateFieldLabel { "Birth date" }
            DateFieldInput {}
        }
    }
}
```

## Parts & Props

- `DateField`: Root container (`data-slot="date-field"`) wrapping `monoxus::date_field::DateFieldRoot`. Accepts `value`, `default_value`, `on_value_change`, `placeholder`, `default_placeholder`, `on_placeholder_change`, `granularity: Option<Granularity>`, `hour_cycle: Option<HourCycle>`, `locale`, `hide_time_zone`, `min_value`, `max_value`, `disabled`, `read_only`, `required`, `read_only_segments`, `is_date_unavailable`, `validate`, `on_invalid`, `error_message_id`, `dir`, `id`, `class`, `style`, and `children`.
- `DateFieldLabel`: Accessible label (`data-slot="date-field-label"`); clicking focuses the first interactive segment.
- `DateFieldInput`: Styled segment container (`data-slot="date-field-input"`). Accepts `name`, `form`, `render_children`, `on_focus_out`, `child`, and `children`. Automatically renders styled `DateFieldSegment`s when neither `children` nor `render_children` is provided.
- `DateFieldSegment`: Individual spinbutton or literal segment (`data-slot="date-field-segment"`). Requires `part: SegmentKind`; accepts `index: Option<usize>`, `id`, `class`, `style`, `child`, and `children`.

## Accessibility

`DateField` wraps `monoxus::date_field` primitives with `role="group"` on the input container and `role="spinbutton"` on each editable segment, supporting numeric entry, `ArrowUp`/`ArrowDown` stepping, `ArrowLeft`/`ArrowRight` segment navigation, and `Backspace` clearing.
