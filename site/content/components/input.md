---
title: Input
description: A text input component for forms and user data entry with built-in styling and accessibility features.
section: Components
order: 55
---

<ComponentPreview name="input-demo" previewClassName="*:max-w-xs" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add input
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="input" title="src/components/ui/input.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::Input;

#[component]
pub fn Example() -> Element {
    rsx! {
        Input { r#type: "email", placeholder: "Email" }
    }
}
```

## Basic

<ComponentPreview name="input-basic" previewClassName="*:max-w-xs" />

## Field

Use `Field`, `FieldLabel`, and `FieldDescription` to create an input with a label and description.

<ComponentPreview name="input-field" previewClassName="*:max-w-xs" />

## Field Group

Use `FieldGroup` to show multiple `Field` blocks and to build forms.

<ComponentPreview name="input-fieldgroup" previewClassName="*:max-w-xs" />

## Disabled

Use `disabled: true` to disable the input. Pass `disabled: true` on the enclosing `Field` to style the disabled label and description.

<ComponentPreview name="input-disabled" previewClassName="*:max-w-xs" />

## Invalid

Pass `invalid: true` on `Field` and `"aria-invalid": "true"` on `Input` to style the invalid state for visual and assistive technology users.

<ComponentPreview name="input-invalid" previewClassName="*:max-w-xs" />

## File

Use `r#type: "file"` to create a file input.

<ComponentPreview name="input-file" previewClassName="*:max-w-xs" />

## Inline

Use `Field` with `orientation: FieldOrientation::Horizontal` to pair an input with an action button.

<ComponentPreview name="input-inline" previewClassName="*:max-w-xs" />

## Grid

Use a grid layout to place multiple inputs side by side.

<ComponentPreview name="input-grid" previewClassName="p-6" />

## Required

Use `required: true` to indicate required inputs.

<ComponentPreview name="input-required" previewClassName="*:max-w-xs" />

## Badge

Use `Badge` inside `FieldLabel` to highlight a beta or recommended field.

<ComponentPreview name="input-badge" previewClassName="*:max-w-xs" />

## Input Group

To add icons, text, or buttons inside an input, use the `InputGroup` component. See [Input Group](/docs/components/input-group) for more examples.

<ComponentPreview name="input-input-group" previewClassName="*:max-w-xs" />

## Button Group

To join buttons with an input, use the `ButtonGroup` component. See [Button Group](/docs/components/button-group) for more examples.

<ComponentPreview name="input-button-group" previewClassName="*:max-w-xs" />

## Form

A full form example combining multiple inputs, a `Select`, and form actions.

<ComponentPreview name="input-form" previewClassName="h-[32rem]" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="input-rtl" direction="rtl" previewClassName="*:max-w-xs" />

## Accessibility

When placed inside a `Field`, `Input` automatically inherits its associated `id`, `aria-describedby`, `aria-invalid`, and `disabled` attributes. When used standalone, pair it with a `Label` using matching `r#for` and `id` values.

## API Reference

| Prop | Type | Default |
| --- | --- | --- |
| `id` | `Option<String>` | `None` |
| `r#type` | `Option<String>` | `None` |
| `class` | `Option<String>` | `None` |
| `attributes` | `Vec<Attribute>` (`extends = input`) | `vec![]` |
