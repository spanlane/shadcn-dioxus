---
title: Switch
description: A control that allows the user to toggle between checked and not checked.
section: Components
order: 185
links:
  doc: monoxus:switch
  api: monoxus:switch#api-reference
---

<ComponentPreview
  name="switch-demo"
  description="Interactive Switch paired with an accessible Label."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add switch
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="switch" title="src/components/ui/switch.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Label, Switch, SwitchSize};
```

```rust showLineNumbers
let mut enabled = use_signal(|| false);

rsx! {
    div { class: "flex items-center gap-2",
        Switch {
            id: "airplane-mode",
            size: SwitchSize::Default,
            checked: Some(enabled()),
            on_checked_change: move |next| enabled.set(next),
        }
        Label { r#for: "airplane-mode", "Airplane Mode" }
    }
}
```

## Description

Pair `Switch` with `Field`, `FieldContent`, `FieldLabel`, and `FieldDescription` for settings rows:

<ComponentPreview name="switch-description" />

## Choice Card

Wrap a horizontal `Field` inside `FieldLabel` with `has_field: true` for clickable card-style toggles:

<ComponentPreview name="switch-choice-card" />

## Disabled

Pass `disabled: true` on both `Switch` and its enclosing `Field`:

<ComponentPreview name="switch-disabled" />

## Invalid

Pass `invalid: Some(true)` on `Switch` and `invalid: true` on `Field` to render validation styling:

<ComponentPreview name="switch-invalid" />

## Size

Use `SwitchSize::Sm` or `SwitchSize::Default` to adjust the track and thumb size:

<ComponentPreview name="switch-size" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="switch-rtl" direction="rtl" />
