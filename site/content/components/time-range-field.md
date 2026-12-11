---
title: Time Range Field
description: A segmented start-and-end wall-clock time input with coordinated range validation and keyboard segment navigation.
section: Components
order: 330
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

## API Reference

### TimeRangeField

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `Option<TimeRange>` | `None` | Controlled start-and-end time range. |
| `default_value` | `Option<TimeRange>` | `None` | Initial uncontrolled range. |
| `on_value_change` | `Option<EventHandler<TimeRange>>` | `None` | Fired when either endpoint changes. |
| `start_value` / `end_value` | `Option<Option<TimeValue>>` | `None` | Endpoint-specific controlled values. |
| `on_start_value_change` / `on_end_value_change` | `Option<EventHandler<Option<TimeValue>>>` | `None` | Endpoint-specific change callbacks. |
| `placeholder` / `default_placeholder` | `Option<TimeValue>` | `None` | Starting reference time when stepping empty segments. |
| `granularity` | `TimeGranularity` | `Minute` | Visible precision (`Hour`, `Minute`, `Second`). |
| `hour_cycle` | `Option<HourCycle>` | Locale default | Selects `H12` or `H24` clock display. |
| `locale` | `Option<CalendarLocale>` | `EnUs` | Controls segment formatting, separators, and placeholders. |
| `min_value` / `max_value` | `Option<TimeValue>` | `None` | Inclusive lower and upper validation bounds. |
| `disabled` / `read_only` / `required` | `bool` | `false` | Standard form control state flags. |
| `read_only_segments` | `Vec<EditableSegmentKind>` | `[]` | Locks specific segments across both endpoints. |
| `validate` | `Option<Callback<TimeRange, Option<Vec<String>>>>` | `None` | Custom range validator returning error messages when invalid. |
| `on_invalid` | `Option<EventHandler<FieldInvalidEvent>>` | `None` | Fired with `FieldInvalidReason` (`RangeOrder`, `Min`, `Max`, `Custom`) on invalid input. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`). |

### Subcomponents

| Component | Key Props | Description |
| --- | --- | --- |
| `TimeRangeFieldLabel` | `class`, `child` | Accessible label that focuses the first start segment when clicked. |
| `TimeRangeFieldInput` | `kind: RangeFieldInputKind`, `name`, `form`, `render_children`, `child`, `class` | Styled endpoint container (`Start` or `End`) that auto-renders segments. |
| `TimeRangeFieldStartInput` / `TimeRangeFieldEndInput` | `name`, `form`, `render_children`, `child`, `class` | Convenience wrappers pre-bound to `Start` and `End`. |
| `TimeRangeFieldSegment` | `part: SegmentKind`, `index`, `class`, `child` | Individual `role="spinbutton"` or literal separator segment. |

## Accessibility

`TimeRangeField` exposes `role="group"` on the root container linked to `TimeRangeFieldLabel` and `role="spinbutton"` on each editable segment across both start and end inputs. Arrow navigation flows smoothly between the last segment of the start input and the first segment of the end input, and range order or bound violations reflect via `data-invalid` and `aria-invalid`.
