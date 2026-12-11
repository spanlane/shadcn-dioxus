---
title: Label
description: Renders an accessible label associated with controls.
section: Components
order: 65
---

<ComponentPreview name="label-demo" />

<Callout>
For form fields, use the [Field](/docs/components/field) component which includes built-in label, description, and error handling.
</Callout>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add label
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="label" title="src/components/ui/label.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Input, Label};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid gap-2",
            Label { r#for: "email", "Your email address" }
            Input { id: "email", r#type: "email", placeholder: "you@example.com" }
        }
    }
}
```

## Label in Field

For form fields, use the [Field](/docs/components/field) component which includes built-in `FieldLabel`, `FieldDescription`, and `FieldError` components.

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, Input};

#[component]
pub fn Example() -> Element {
    rsx! {
        Field {
            FieldLabel { r#for: "email", "Your email address" }
            Input { id: "email", r#type: "email" }
        }
    }
}
```

<ComponentPreview name="field-demo" previewClassName="h-[44rem]" />

## Disabled

Pass `disabled: Some(true)` on `Label` (or disable the enclosing `Field` or peer control) to apply muted, non-interactive disabled styling.

<ComponentPreview name="label-disabled" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="label-rtl" direction="rtl" />

## Accessibility

Associate every `Label` with its control using `r#for` matching the control's `id`, or compose `FieldLabel` inside a `Field` to bind the label automatically. Clicking the label moves focus to or toggles the associated control, and assistive technology announces the label text when the control is focused.

## API Reference

### Label

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `r#for` | `Option<String>` | `None` | Matches the `id` of the associated form control. |
| `disabled` | `Option<bool>` | `None` | Marks the label disabled (`data-disabled`) with muted opacity and `pointer-events-none`. |
| `invalid` | `Option<bool>` | `None` | Reflects invalid validation state on the label (`data-invalid`). |
| `required` | `Option<bool>` | `None` | Marks the label as corresponding to a required control (`data-required`). |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering a custom element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the label element. |
