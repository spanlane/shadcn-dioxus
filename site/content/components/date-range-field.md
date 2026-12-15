---
title: Date Range Field
description: A segmented start-and-end date input with coordinated range validation and keyboard segment navigation.
section: Components
order: 320
links:
  doc: monoxus:date-range-field
  api: monoxus:date-range-field#api-reference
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
use shadcn_dioxus::{CalendarDate, DateRangeField, DateValue, DateValueRange};
```

```rust showLineNumbers
let start = CalendarDate::new(2026, 4, 15).map(DateValue::Date);
let end = CalendarDate::new(2026, 4, 20).map(DateValue::Date);
let initial = DateValueRange::new(start, end);

rsx! {
    DateRangeField::Root {
        default_value: Some(initial),
        default_placeholder: start,
        DateRangeField::Label { "Trip dates" }
        div {
            class: "flex items-center gap-2",
            DateRangeField::StartInput {}
            span { class: "text-muted-foreground", "–" }
            DateRangeField::EndInput {}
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
