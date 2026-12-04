---
title: Input
description: Displays a form input field or a component that looks like an input field.
section: Components
order: 55
---

<ComponentPreview name="input-demo" description="Text Input with placeholder, disabled state, and invalid styling." />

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

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="input" title="src/components/ui/input.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::Input;

#[component]
pub fn Example() -> Element {
    rsx! {
        Input { r#type: "email", placeholder: "Email" }
    }
}
```

## Accessibility

`Input` wires `monoxus::field::use_field_control_with_id` so it automatically inherits `id`, `aria-describedby`, `aria-invalid`, and `disabled` state when placed inside a `Field` context. Pair standalone inputs with a `Label` using matching `r#for` and `id` attributes.
