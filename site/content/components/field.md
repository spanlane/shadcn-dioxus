---
title: Field
description: Combine labels, controls, and help text to compose accessible form fields and grouped inputs.
section: Components
order: 150
---

<ComponentPreview name="field-demo" previewClassName="h-[800px] p-6 md:h-[850px]" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add field
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Make sure the `separator` component is installed in your project.</Step>

```bash
shadcn-dioxus add separator
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="field" title="src/components/ui/field.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldOrientation,
    FieldSet, Input, Switch,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        FieldSet {
            FieldLegend { "Profile" }
            FieldDescription { "This appears on invoices and emails." }
            FieldGroup {
                Field {
                    FieldLabel { r#for: "name", "Full name" }
                    Input { id: "name", autocomplete: "off", placeholder: "Evil Rabbit" }
                    FieldDescription { "This appears on invoices and emails." }
                }
                Field {
                    invalid: true,
                    FieldLabel { r#for: "username", "Username" }
                    Input { id: "username", autocomplete: "off", "aria-invalid": "true" }
                    FieldError { "Choose another username." }
                }
                Field {
                    orientation: FieldOrientation::Horizontal,
                    Switch { id: "newsletter" }
                    FieldLabel { r#for: "newsletter", "Subscribe to the newsletter" }
                }
            }
        }
    }
}
```

## Composition

### Field

A single control with label, helper text, and validation.

```text
Field
├── FieldLabel
├── Input / Textarea / Switch / Select
├── FieldDescription
└── FieldError
```

### FieldGroup

Related fields in one group. Use `FieldSeparator` between sections when needed.

```text
FieldGroup
├── Field
│   ├── FieldLabel
│   ├── Input / Textarea / Switch / Select
│   ├── FieldDescription
│   └── FieldError
├── FieldSeparator
└── Field
    ├── FieldLabel
    └── Input / Textarea / Switch / Select
```

### FieldSet

Semantic grouping with a legend and description, usually containing a `FieldGroup`.

```text
FieldSet
├── FieldLegend
├── FieldDescription
└── FieldGroup
    ├── Field
    │   ├── FieldLabel
    │   ├── Input / Textarea / Switch / Select
    │   ├── FieldDescription
    │   └── FieldError
    └── Field
        ├── FieldLabel
        └── Input / Textarea / Switch / Select
```

## Anatomy

The `Field` family composes accessible form layouts with automatic ARIA wiring between labels, descriptions, errors, and controls:

```rust showLineNumbers
Field {
    FieldLabel { r#for: "input-id", "Label" }
    // Input, Select, Switch, Checkbox, Textarea, etc.
    FieldDescription { "Optional helper text." }
    FieldError { "Validation message." }
}
```

- `Field` is the core wrapper for a single field.
- `FieldContent` is a flex column that groups label and description alongside a checkbox, radio, or switch.
- Wrap related fields with `FieldGroup`, and use `FieldSet` with `FieldLegend` for semantic grouping.

## Form

See the [Forms](/docs/forms) documentation for building validated forms with `Field` and `formoxus`.

## Input

<ComponentPreview name="field-input" />

## Textarea

<ComponentPreview name="field-textarea" />

## Select

<ComponentPreview name="field-select" />

## Slider

<ComponentPreview name="field-slider" />

## Fieldset

<ComponentPreview name="field-fieldset" />

## Checkbox

<ComponentPreview name="field-checkbox" previewClassName="h-[32rem]" />

## Radio

<ComponentPreview name="field-radio" />

## Switch

<ComponentPreview name="field-switch" />

## Choice Card

Wrap `Field` components inside `FieldLabel` (with `has_field: true`) to create selectable card groups with `RadioGroupItem`, `Checkbox`, or `Switch`.

<ComponentPreview name="field-choice-card" />

## Field Group

Stack `Field` components with `FieldGroup` and divide sections with `FieldSeparator`.

<ComponentPreview name="field-group" previewClassName="h-96" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="field-rtl" direction="rtl" previewClassName="h-auto p-6" />

## Responsive Layout

- **Vertical fields:** Default (`FieldOrientation::Vertical`) stacks label, control, and helper text.
- **Horizontal fields:** Set `orientation: FieldOrientation::Horizontal` to align label and control side by side. Pair with `FieldContent` and `has_content: true` when showing descriptions.
- **Responsive fields:** Set `orientation: FieldOrientation::Responsive` inside a `FieldGroup` to stack on narrow containers and switch to horizontal rows at `@md/field-group`.

<ComponentPreview name="field-responsive" previewClassName="h-[650px] p-6 md:h-[500px] md:p-10" />

## Validation and Errors

- Pass `invalid: true` on `Field` to style the field in its invalid state and propagate `aria-invalid` to supported child controls.
- Render `FieldError` immediately after the control or inside `FieldContent`. Pass `errors: Vec<String>` to deduplicate repeated validation messages automatically and render a bulleted list when multiple messages are present.

```rust showLineNumbers /invalid: true/ /FieldError/
Field {
    invalid: true,
    FieldLabel { r#for: "email", "Email" }
    Input { id: "email", r#type: "email" }
    FieldError {
        errors: vec![
            "Enter a valid email address.".to_string(),
        ],
    }
}
```

## Accessibility

- `FieldSet` and `FieldLegend` render semantic `<fieldset>` and `<legend>` elements for assistive technology.
- `Field` sets `role="group"`, links descriptions and errors into `aria-describedby`, and forwards invalid and disabled states to child controls.
- `FieldError` announces validation changes through its live region (`FieldErrorLiveMode`).

## API Reference

### FieldSet

Semantic `<fieldset>` container grouping related form fields.

| Prop | Type | Default |
| --- | --- | --- |
| `disabled` | `bool` | `false` |
| `invalid` | `bool` | `false` |
| `orientation` | `FieldOrientation` | `FieldOrientation::Vertical` |
| `class` | `Option<String>` | `None` |

### FieldLegend

Caption `<legend>` for a `FieldSet`.

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `FieldLegendVariant` (`Legend \| Label`) | `FieldLegendVariant::Legend` |
| `class` | `Option<String>` | `None` |

### FieldGroup

Layout wrapper that stacks `Field` items and establishes the `@container/field-group` query context.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### Field

Core wrapper for an individual field with orientation and validation state propagation.

| Prop | Type | Default |
| --- | --- | --- |
| `orientation` | `FieldOrientation` (`Vertical \| Horizontal \| Responsive`) | `FieldOrientation::Vertical` |
| `invalid` | `bool` | `false` |
| `disabled` | `bool` | `false` |
| `required` | `bool` | `false` |
| `read_only` | `bool` | `false` |
| `has_content` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### FieldContent

Flex column grouping label, title, and description beside a control.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### FieldLabel

Form label automatically associated with its enclosing `Field` control.

| Prop | Type | Default |
| --- | --- | --- |
| `r#for` | `Option<String>` | `None` |
| `has_field` | `bool` | `false` |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` |
| `class` | `Option<String>` | `None` |

### FieldTitle

Non-`<label>` title element with label typography inside `FieldContent`.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### FieldDescription

Helper text automatically wired into `aria-describedby`.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### FieldSeparator

Horizontal divider between sections inside `FieldGroup` with optional centered label content.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### FieldError

Validation error message container with built-in deduplication and live-region announcements.

| Prop | Type | Default |
| --- | --- | --- |
| `errors` | `Vec<String>` | `vec![]` |
| `force_mount` | `bool` | `false` |
| `live_mode` | `FieldErrorLiveMode` | `FieldErrorLiveMode::Polite` |
| `class` | `Option<String>` | `None` |
