---
title: Label
description: Renders an accessible label associated with form controls.
section: Components
order: 65
---

<ComponentPreview name="label-demo" description="Label paired with a form Input control." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="label" title="src/components/ui/label.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Input, Label};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid gap-2",
            Label { r#for: "email", "Email address" }
            Input { id: "email", r#type: "email", placeholder: "you@example.com" }
        }
    }
}
```

## Accessibility

`Label` wraps `monoxus::Label` and emits `data-slot="label"`. Associate it with a form control via `r#for` (or place it inside a `Field`) so clicking the label focuses the control and screen readers announce the label text.
