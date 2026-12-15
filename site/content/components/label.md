---
title: Label
description: Renders an accessible label associated with controls.
section: Components
order: 65
links:
  doc: monoxus:label
  api: monoxus:label#api-reference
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
use shadcn_dioxus::{Input, Label};
```

```rust showLineNumbers
rsx! {
    div { class: "grid gap-2",
        Label { r#for: "email", "Your email address" }
        Input { id: "email", r#type: "email", placeholder: "you@example.com" }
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
