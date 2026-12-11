---
title: Textarea
description: Displays a form textarea or a component that looks like a textarea.
section: Components
order: 105
---

<ComponentPreview
  name="textarea-demo"
  description="Multi-line textarea with placeholder and auto-sizing support."
  previewClassName="*:max-w-xs"
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add textarea
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="textarea" title="src/components/ui/textarea.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::Textarea;

#[component]
pub fn Example() -> Element {
    rsx! {
        Textarea {
            rows: Some(4),
            placeholder: "Type your message here.",
        }
    }
}
```

## Field

Use `Field`, `FieldLabel`, and `FieldDescription` to create a textarea with an associated label and helper text.

<ComponentPreview
  name="textarea-field"
  previewClassName="*:max-w-xs"
/>

## Disabled

Use the `disabled` attribute to disable the textarea. Pass `disabled: true` to the enclosing `Field` to style the disabled state across the label and control.

<ComponentPreview
  name="textarea-disabled"
  previewClassName="*:max-w-xs"
/>

## Invalid

Pass `"aria-invalid": "true"` on the textarea and `invalid: true` on the enclosing `Field` to highlight validation errors.

<ComponentPreview
  name="textarea-invalid"
  previewClassName="*:max-w-xs"
/>

## Button

Pair `Textarea` with `Button` to build a quick message composer.

<ComponentPreview
  name="textarea-button"
  previewClassName="*:max-w-xs"
/>

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="textarea-rtl" direction="rtl" />

## API Reference

### Textarea

Renders a styled native `<textarea>` element integrated with enclosing `Field` context.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `id` | `Option<String>` | `None` | Explicit element ID; coordinates automatically with an enclosing `FieldLabel`. |
| `rows` | `Option<u32>` | `None` | Visible text line height for predictable multi-line sizing across runtimes. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged with the default textarea styles. |
| `attributes` | `Vec<Attribute>` | `[]` | Native `<textarea>` and global HTML attributes (`placeholder`, `value`, `disabled`, `aria-invalid`, `oninput`, etc.). |

## Accessibility

`Textarea` renders a native `<textarea>` element and automatically wires its `id`, `aria-describedby`, `aria-invalid`, and `disabled` state when placed inside a `Field`. Always pair it with a visible `FieldLabel` or `Label` (or an `aria-label` when visually hidden) so assistive technologies announce its purpose.
