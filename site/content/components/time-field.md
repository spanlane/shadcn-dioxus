---
title: Time Field
description: A segmented wall-clock time input supporting 12-hour and 24-hour cycles, configurable granularity, and keyboard spinbutton editing.
section: Components
order: 325
links:
  doc: monoxus:time-field
  api: monoxus:time-field#api-reference
---

<ComponentPreview
  name="time-field-demo"
  description="Interactive segmented time field with keyboard spinbutton editing."
/>

<Callout variant="note" icon="info" title="Registry Extension">
`TimeField` is a first-class registry extension (`shadcn-dioxus add time-field`) styled with semantic Tailwind v4 tokens matching `Input`, adapting automatically across all registry styles and themes.
</Callout>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="time-field" title="src/components/ui/time_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Pass a deterministic `default_value` or `default_placeholder` (such as `CalendarTime::new(9, 30, 0, 0)`) when rendering under SSG or SSR so server and client hydration match.

```rust showLineNumbers
use shadcn_dioxus::{CalendarTime, TimeField, TimeValue};
```

```rust showLineNumbers
let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);

rsx! {
    TimeField::Root {
        default_value: initial,
        default_placeholder: initial,
        TimeField::Label { "Start time" }
        TimeField::Input {}
    }
}
```

## Composition

Use the following composition to build a `TimeField`. `TimeFieldInput` automatically renders styled `TimeFieldSegment`s when no custom children or `render_children` callback is provided:

```text
TimeField
├── TimeFieldLabel
└── TimeFieldInput
    └── TimeFieldSegment (auto-rendered per granularity & hour cycle)
```

## Controlled Value

Bind `value: Some(signal())` and `on_value_change` to synchronize the field with external controls or form state.

<ComponentPreview name="time-field-controlled" />

## Granularity

Set `granularity` to `TimeGranularity::Hour`, `TimeGranularity::Minute` (default), or `TimeGranularity::Second` to control which segments are displayed.

<ComponentPreview name="time-field-granularity" />

## Hour Cycle

Pass `hour_cycle: Some(HourCycle::H12)` or `Some(HourCycle::H24)` to switch between 12-hour AM/PM display and 24-hour clock format.

<ComponentPreview name="time-field-hour-cycle" />

## Validation (Min & Max)

Combine `min_value`, `max_value`, and a custom `validate` callback with `on_invalid` to enforce allowed hours and surface inline feedback.

<ComponentPreview name="time-field-min-max" />

## Disabled & Read-Only

Disable the entire field with `disabled: true`, prevent edits with `read_only: true`, or lock individual segments using `read_only_segments`.

<ComponentPreview name="time-field-disabled" />
