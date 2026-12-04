---
title: Textarea
description: Displays a form textarea or a component that looks like a textarea.
section: Components
order: 105
---

<ComponentPreview name="textarea-demo" description="Multi-line Textarea with placeholder and rows support." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="textarea" title="src/components/ui/textarea.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::Textarea;

#[component]
pub fn Example() -> Element {
    rsx! {
        Textarea { placeholder: "Type your message here.", rows: 4 }
    }
}
```

## Accessibility

`Textarea` wires `monoxus::field::use_field_control_with_id` for `id`, `aria-describedby`, `aria-invalid`, and `disabled` state. For Blitz Native compatibility where `field-sizing: content` is not supported, `Textarea` provides an explicit `min-h-16` baseline and supports the `rows` attribute.
