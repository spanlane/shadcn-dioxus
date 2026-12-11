---
title: Date Range Field
description: A segmented start-and-end date input with coordinated range validation and keyboard segment navigation.
section: Components
order: 320
---

<ComponentPreview
  name="date-range-field-demo"
  description="Interactive segmented date range field with coordinated start and end inputs."
/>

<Callout variant="note" icon="info" title="Monoxus-Native Extension">
`DateRangeField` coordinates two segmented [Date Field](/docs/components/date-field) endpoints under a single accessible group (`shadcn-dioxus add date-range-field`), styled with semantic Tailwind v4 tokens matching `Input`.
</Callout>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="date-range-field" title="src/components/ui/date_range_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarDate, DateRangeField, DateRangeFieldEndInput, DateRangeFieldLabel,
    DateRangeFieldStartInput, DateValue, DateValueRange,
};

#[component]
pub fn Example() -> Element {
    let start = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
    let end = CalendarDate::new(2026, 4, 20).map(DateValue::Date);
    let initial = DateValueRange::new(start, end);

    rsx! {
        DateRangeField {
            default_value: Some(initial),
            default_placeholder: start,
            DateRangeFieldLabel { "Trip dates" }
            div {
                class: "flex items-center gap-2",
                DateRangeFieldStartInput {}
                span { class: "text-muted-foreground", "–" }
                DateRangeFieldEndInput {}
            }
        }
    }
}
```

## Composition

Use `DateRangeFieldStartInput` and `DateRangeFieldEndInput` (or `DateRangeFieldInput` with `kind: RangeFieldInputKind::Start | End`) inside `DateRangeField`:

```text
DateRangeField
├── DateRangeFieldLabel
├── DateRangeFieldStartInput
│   └── DateRangeFieldSegment (auto-rendered)
└── DateRangeFieldEndInput
    └── DateRangeFieldSegment (auto-rendered)
```

## Controlled Range

Bind `value: Some(range())` and `on_value_change` to update both endpoints programmatically from quick presets or external state.

<ComponentPreview name="date-range-field-controlled" />

## Granularity & Date-Time Range

Supply `CalendarDateTime` endpoints with `granularity: Some(Granularity::Minute)` and `hour_cycle: Some(HourCycle::H24)` for time-aware range inputs.

<ComponentPreview name="date-range-field-granularity" />

## Validation

`DateRangeField` automatically validates that the end date is not earlier than the start date (`FieldInvalidReason::RangeOrder`), alongside `min_value`, `max_value`, and custom `validate` checks.

<ComponentPreview name="date-range-field-validation" />

## Localization

Switch `locale: Some(CalendarLocale::EnUs | EnGb | KoKr | Iso)` to format both endpoints consistently for the target region.

<ComponentPreview name="date-range-field-locale" />

## Disabled & Read-Only

Set `disabled: true` or `read_only: true` on `DateRangeField` to apply the state across both endpoint inputs simultaneously.

<ComponentPreview name="date-range-field-disabled" />

## API Reference

### DateRangeField

| Prop | Type | Default | Description |
|---|---|---|---|
| `value` | `Option<DateValueRange>` | `None` | Controlled start/end date range. |
| `default_value` | `Option<DateValueRange>` | `None` | Initial uncontrolled range. |
| `on_value_change` | `Option<EventHandler<DateValueRange>>` | `None` | Fired whenever either endpoint commits a change. |
| `start_value` / `end_value` | `Option<Option<DateValue>>` | `None` | Optional per-endpoint controlled values. |
| `on_start_value_change` / `on_end_value_change` | `Option<EventHandler<Option<DateValue>>>` | `None` | Per-endpoint change callbacks. |
| `placeholder` / `default_placeholder` | `Option<DateValue>` | `None` | Reference value used when stepping empty segments. |
| `today` | `Option<CalendarDate>` | `None` | Explicit reference date for deterministic SSR/SSG rendering. |
| `granularity` | `Option<Granularity>` | Inferred | Visible precision (`Day`, `Hour`, `Minute`, `Second`). |
| `hour_cycle` | `Option<HourCycle>` | Locale default | Selects `H12` or `H24` clock display. |
| `locale` | `Option<CalendarLocale>` | `EnUs` | Controls segment ordering, separators, and placeholders. |
| `min_value` / `max_value` | `Option<DateValue>` | `None` | Inclusive lower and upper range bounds. |
| `disabled` / `read_only` / `required` | `bool` | `false` | Shared form control flags for both endpoints. |
| `read_only_segments` | `Vec<EditableSegmentKind>` | `[]` | Locks specific segments across both inputs. |
| `is_date_unavailable` | `Option<Callback<CalendarDate, bool>>` | `None` | Marks specific dates unavailable. |
| `validate` | `Option<Callback<DateValueRange, Option<Vec<String>>>>` | `None` | Custom range validator returning error messages. |
| `on_invalid` | `Option<EventHandler<FieldInvalidEvent>>` | `None` | Fired when range order, bounds, or custom validation fails. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`). |

### Subcomponents

| Component | Key Props | Description |
|---|---|---|
| `DateRangeFieldLabel` | `class`, `child` | Accessible group label focusing the first interactive start segment on click. |
| `DateRangeFieldInput` | `kind: RangeFieldInputKind`, `name`, `form`, `render_children`, `class` | Styled endpoint container (`Start` or `End`). |
| `DateRangeFieldStartInput` / `DateRangeFieldEndInput` | `name`, `form`, `render_children`, `class` | Convenience wrappers pre-bound to `Start` and `End`. |
| `DateRangeFieldSegment` | `part: SegmentKind`, `index`, `class`, `child` | Individual `role="spinbutton"` or literal separator segment. |

## Accessibility

`DateRangeField` exposes `role="group"` on the root container linked to `DateRangeFieldLabel` and `role="spinbutton"` on each editable segment across both endpoints. Arrow keys seamlessly traverse from the last segment of the start input into the first segment of the end input, and invalid ranges set `data-invalid` and `aria-invalid` consistently.
