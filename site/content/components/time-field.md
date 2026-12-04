---
title: Time Field
description: A segmented wall-clock time input supporting 12-hour and 24-hour cycles, configurable granularity, and keyboard spinbutton editing.
section: Components
order: 325
---

<ComponentPreview name="time-field-demo" description="Interactive segmented time field with deterministic default value and keyboard navigation." />

> **Note:** `TimeField` is a Monoxus-native registry extension (`shadcn-dioxus add time-field`) styled with Tailwind v4 semantic tokens aligned with `Input` so it adapts across all registry styles.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add time-field
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="time-field" title="src/components/ui/time_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass a deterministic `default_value` or `default_placeholder` (such as `CalendarTime::new(9, 30, 0, 0)`) when rendering under SSG or SSR so server and client hydration match.

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, TimeField, TimeFieldInput, TimeFieldLabel, TimeValue};

#[component]
pub fn Example() -> Element {
    let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);

    rsx! {
        TimeField {
            default_value: initial,
            TimeFieldLabel { "Start time" }
            TimeFieldInput {}
        }
    }
}
```

## Parts & Props

- `TimeField`: Root container (`data-slot="time-field"`) wrapping `monoxus::time_field::TimeFieldRoot`. Accepts `value`, `default_value`, `on_value_change`, `placeholder`, `default_placeholder`, `on_placeholder_change`, `granularity: TimeGranularity`, `hour_cycle: Option<HourCycle>`, `locale`, `min_value`, `max_value`, `disabled`, `read_only`, `required`, `read_only_segments`, `validate`, `on_invalid`, `error_message_id`, `dir`, `id`, `class`, `style`, and `children`.
- `TimeFieldLabel`: Accessible label (`data-slot="time-field-label"`); clicking focuses the first interactive segment.
- `TimeFieldInput`: Styled segment container (`data-slot="time-field-input"`). Accepts `name`, `form`, `render_children`, `on_focus_out`, `child`, and `children`. Automatically renders styled `TimeFieldSegment`s when neither `children` nor `render_children` is provided.
- `TimeFieldSegment`: Individual spinbutton or literal segment (`data-slot="time-field-segment"`). Requires `part: SegmentKind`; accepts `index: Option<usize>`, `id`, `class`, `style`, `child`, and `children`.

## Accessibility

`TimeField` wraps `monoxus::time_field` primitives with `role="group"` on the input container and `role="spinbutton"` on each editable time segment, supporting numeric entry, AM/PM toggling, `ArrowUp`/`ArrowDown` stepping, and `ArrowLeft`/`ArrowRight` segment navigation.
