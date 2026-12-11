---
title: Date Field
description: A segmented date and date-time input with keyboard spinbutton editing, locale formatting, and validation.
section: Components
order: 315
---

<ComponentPreview
  name="date-field-demo"
  description="Interactive segmented date field with keyboard spinbutton navigation."
/>

<Callout variant="note" icon="info" title="Monoxus-Native Extension">
`DateField` is a first-class registry extension (`shadcn-dioxus add date-field`) styled with semantic Tailwind v4 tokens matching `Input`, adapting automatically across all registry styles and themes.
</Callout>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="date-field" title="src/components/ui/date_field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{CalendarDate, DateField, DateFieldInput, DateFieldLabel, DateValue};

#[component]
pub fn Example() -> Element {
    let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);

    rsx! {
        DateField {
            default_value: initial,
            default_placeholder: initial,
            DateFieldLabel { "Birth date" }
            DateFieldInput {}
        }
    }
}
```

## Composition

Use the following composition to build a `DateField`. `DateFieldInput` automatically renders styled `DateFieldSegment`s when no custom children or `render_children` callback is provided:

```text
DateField
├── DateFieldLabel
└── DateFieldInput
    └── DateFieldSegment (auto-rendered per locale & granularity)
```

## Controlled Value

Bind `value: Some(signal())` and `on_value_change` to synchronize the field with external controls or form state.

<ComponentPreview name="date-field-controlled" />

## Granularity & Date-Time

Pass `granularity: Some(Granularity::Day | Hour | Minute | Second)` and `hour_cycle: Some(HourCycle::H12 | H24)` to switch between pure dates and full date-time timestamps.

<ComponentPreview name="date-field-granularity" />

## Validation

Combine `min_value`, `max_value`, `is_date_unavailable`, and a custom `validate` callback with `on_invalid` to enforce domain constraints and display contextual feedback.

<ComponentPreview name="date-field-validation" />

## Localization

Set `locale: Some(CalendarLocale::EnUs | EnGb | KoKr | Iso | Custom(...))` to adapt segment ordering, literal separators, and segment placeholders without relying on browser `Intl` APIs.

<ComponentPreview name="date-field-locale" />

## Disabled & Read-Only

Disable the entire field with `disabled: true`, prevent edits with `read_only: true`, or lock individual segments with `read_only_segments`.

<ComponentPreview name="date-field-disabled" />

## API Reference

### DateField

| Prop | Type | Default | Description |
|---|---|---|---|
| `value` | `Option<Option<DateValue>>` | `None` | Controlled date or date-time value. |
| `default_value` | `Option<DateValue>` | `None` | Initial uncontrolled value. |
| `on_value_change` | `Option<EventHandler<Option<DateValue>>>` | `None` | Fired whenever the committed value changes. |
| `placeholder` / `default_placeholder` | `Option<DateValue>` | `None` | Starting reference value when stepping empty segments. |
| `today` | `Option<CalendarDate>` | `None` | Explicit reference date for deterministic SSR/SSG rendering. |
| `granularity` | `Option<Granularity>` | Inferred | Visible precision (`Day`, `Hour`, `Minute`, `Second`). |
| `hour_cycle` | `Option<HourCycle>` | Locale default | Selects `H12` or `H24` clock display for time segments. |
| `locale` | `Option<CalendarLocale>` | `EnUs` | Controls segment ordering, separators, and placeholders. |
| `min_value` / `max_value` | `Option<DateValue>` | `None` | Inclusive lower and upper validation bounds. |
| `disabled` / `read_only` / `required` | `bool` | `false` | Standard form control state flags. |
| `read_only_segments` | `Vec<EditableSegmentKind>` | `[]` | Locks specific segments while keeping sibling segments editable. |
| `is_date_unavailable` | `Option<Callback<CalendarDate, bool>>` | `None` | Marks specific calendar dates unavailable. |
| `validate` | `Option<Callback<DateValue, Option<Vec<String>>>>` | `None` | Custom validator returning error messages when invalid. |
| `on_invalid` | `Option<EventHandler<FieldInvalidEvent>>` | `None` | Fired with `FieldInvalidReason` and messages when validation fails. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`). |

### Subcomponents

| Component | Key Props | Description |
|---|---|---|
| `DateFieldLabel` | `class`, `child` | Accessible label that focuses the first interactive segment when clicked. |
| `DateFieldInput` | `name`, `form`, `render_children`, `child`, `class` | Styled segment group (`role="group"`) that auto-renders `DateFieldSegment`s by default. |
| `DateFieldSegment` | `part: SegmentKind`, `index`, `class`, `child` | Individual `role="spinbutton"` or literal separator segment. |

## Accessibility

`DateField` exposes `role="group"` on the input container linked to `DateFieldLabel` and `role="spinbutton"` with `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and `aria-valuetext` on each editable segment. Users can type digits directly, step values with `ArrowUp`/`ArrowDown` or `PageUp`/`PageDown`, move across segments with `ArrowLeft`/`ArrowRight`, jump to bounds with `Home`/`End`, and clear segments with `Backspace` or `Delete`.
