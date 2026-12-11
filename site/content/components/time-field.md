---
title: Time Field
description: A segmented wall-clock time input supporting 12-hour and 24-hour cycles, configurable granularity, and keyboard spinbutton editing.
section: Components
order: 325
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
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarTime, TimeField, TimeFieldInput, TimeFieldLabel, TimeValue};

#[component]
pub fn Example() -> Element {
    let initial = CalendarTime::new(9, 30, 0, 0).map(TimeValue::Time);

    rsx! {
        TimeField {
            default_value: initial,
            default_placeholder: initial,
            TimeFieldLabel { "Start time" }
            TimeFieldInput {}
        }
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

## API Reference

### TimeField

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `Option<Option<TimeValue>>` | `None` | Controlled wall-clock time or date-time value. |
| `default_value` | `Option<TimeValue>` | `None` | Initial uncontrolled value. |
| `on_value_change` | `Option<EventHandler<Option<TimeValue>>>` | `None` | Fired whenever the committed value changes. |
| `placeholder` / `default_placeholder` | `Option<TimeValue>` | `None` | Starting reference time when stepping empty segments. |
| `granularity` | `TimeGranularity` | `Minute` | Visible precision (`Hour`, `Minute`, `Second`). |
| `hour_cycle` | `Option<HourCycle>` | Locale default | Selects `H12` or `H24` clock display. |
| `locale` | `Option<CalendarLocale>` | `EnUs` | Controls segment formatting, separators, and placeholders. |
| `min_value` / `max_value` | `Option<TimeValue>` | `None` | Inclusive lower and upper validation bounds. |
| `disabled` / `read_only` / `required` | `bool` | `false` | Standard form control state flags. |
| `read_only_segments` | `Vec<EditableSegmentKind>` | `[]` | Locks specific segments while keeping sibling segments editable. |
| `validate` | `Option<Callback<TimeValue, Option<Vec<String>>>>` | `None` | Custom validator returning error messages when invalid. |
| `on_invalid` | `Option<EventHandler<FieldInvalidEvent>>` | `None` | Fired with `FieldInvalidReason` and messages when validation fails. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`). |

### Subcomponents

| Component | Key Props | Description |
| --- | --- | --- |
| `TimeFieldLabel` | `class`, `child` | Accessible label that focuses the first interactive segment when clicked. |
| `TimeFieldInput` | `name`, `form`, `render_children`, `child`, `class` | Styled segment container (`role="group"`) that auto-renders `TimeFieldSegment`s by default. |
| `TimeFieldSegment` | `part: SegmentKind`, `index`, `class`, `child` | Individual `role="spinbutton"` or literal separator segment. |

## Accessibility

`TimeField` exposes `role="group"` on the input container linked to `TimeFieldLabel` and `role="spinbutton"` with `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and `aria-valuetext` on each editable segment. Users can type digits directly, toggle AM/PM with letter keys or arrow keys, step values with `ArrowUp`/`ArrowDown` or `PageUp`/`PageDown`, move across segments with `ArrowLeft`/`ArrowRight`, jump to bounds with `Home`/`End`, and clear segments with `Backspace` or `Delete`.
