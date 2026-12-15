---
title: Date Field
description: A segmented date and date-time input with keyboard spinbutton editing, locale formatting, and validation.
section: Components
order: 315
links:
  doc: monoxus:date-field
  api: monoxus:date-field#api-reference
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
use shadcn_dioxus::{CalendarDate, DateField, DateValue};
```

```rust showLineNumbers
let initial = CalendarDate::new(2026, 4, 15).map(DateValue::Date);

rsx! {
    DateField::Root {
        default_value: initial,
        default_placeholder: initial,
        DateField::Label { "Birth date" }
        DateField::Input {}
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
