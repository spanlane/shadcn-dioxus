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
use shadcn_dioxus::Textarea;
```

```rust showLineNumbers
rsx! {
    Textarea {
        rows: Some(4),
        placeholder: "Type your message here.",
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
