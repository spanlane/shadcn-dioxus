---
title: Time Range Field
description: A segmented start-and-end wall-clock time input with coordinated range validation and keyboard segment navigation.
section: Components
order: 330
links:
  doc: monoxus:time-range-field
  api: monoxus:time-range-field#api-reference
---

<ComponentPreview
  name="time-range-field-demo"
  description="Interactive segmented time range field with start and end inputs."
/>

<Callout variant="note" icon="info" title="Registry Extension">
`TimeRangeField` is a first-class registry extension (`shadcn-dioxus add time-range-field`) combining two coordinated [Time Field](/docs/components/time-field) inputs styled with semantic Tailwind v4 tokens matching `Input`.
</Callout>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="time-range-field" title="src/components/ui/time_range_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass deterministic start and end times (such as `CalendarTime::new(9, 30, 0, 0)` and `CalendarTime::new(17, 0, 0, 0)`) when rendering under SSG or SSR so server and client hydration match.

```rust showLineNumbers
use shadcn_dioxus::{CalendarTime, TimeRange, TimeRangeField, TimeValue};
```

```rust showLineNumbers
let initial = TimeRange::new(
    CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time),
    CalendarTime::new(17, 0, 0, 0).map(TimeValue::Time),
);

rsx! {
    TimeRangeField::Root {
        default_value: Some(initial),
        TimeRangeField::Label { "Office hours" }
        div { class: "flex items-center gap-2",
            TimeRangeField::StartInput {}
            span { class: "text-muted-foreground", "–" }
            TimeRangeField::EndInput {}
        }
    }
}
```

## Composition

Use the following composition to build a `TimeRangeField`. `TimeRangeFieldStartInput` and `TimeRangeFieldEndInput` are pre-bound convenience wrappers around `TimeRangeFieldInput` that auto-render styled `TimeRangeFieldSegment`s:

```text
TimeRangeField
├── TimeRangeFieldLabel
├── TimeRangeFieldStartInput
│   └── TimeRangeFieldSegment (auto-rendered)
└── TimeRangeFieldEndInput
    └── TimeRangeFieldSegment (auto-rendered)
```

## Controlled Value

Bind `value: Some(range())` and `on_value_change` (or endpoint-level `start_value` / `end_value`) to control the range from external presets or form state.

<ComponentPreview name="time-range-field-controlled" />

## Granularity

Set `granularity` to `TimeGranularity::Hour`, `TimeGranularity::Minute` (default), or `TimeGranularity::Second` to control the segment precision on both endpoints.

<ComponentPreview name="time-range-field-granularity" />

## Hour Cycle

Pass `hour_cycle: Some(HourCycle::H12)` or `Some(HourCycle::H24)` to switch both endpoints between 12-hour and 24-hour formatting.

<ComponentPreview name="time-range-field-hour-cycle" />

## Validation (Min & Max)

Enforce inclusive `min_value` and `max_value` bounds as well as automatic start-before-end range order validation via `on_invalid`.

<ComponentPreview name="time-range-field-min-max" />

## Disabled & Read-Only

Disable both endpoints with `disabled: true`, prevent edits with `read_only: true`, or lock individual segments with `read_only_segments`.

<ComponentPreview name="time-range-field-disabled" />
