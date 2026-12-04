---
title: Button Group
description: A container that groups related buttons and text addons together with consistent borders.
section: Components
order: 135
---

<ComponentPreview name="button-group-demo" description="Horizontal and vertical ButtonGroup layouts with buttons, text addons, and separators." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add button-group
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="button-group" title="src/components/ui/button_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonGroupOrientation, ButtonGroupSeparator, ButtonGroupText,
    ButtonVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        ButtonGroup { orientation: ButtonGroupOrientation::Horizontal,
            Button { variant: ButtonVariant::Outline, "Back" }
            ButtonGroupSeparator {}
            ButtonGroupText { outlined: true, "Page 1" }
            Button { variant: ButtonVariant::Outline, "Next" }
        }
    }
}
```

## Accessibility

`ButtonGroup` renders with `role="group"` and `data-orientation="horizontal"|"vertical"` to expose grouped controls to assistive technologies. `ButtonGroupSeparator` wraps `Separator` (defaulting to vertical orientation and `decorative: true`). For Blitz Native compatibility where CSS `:has()` selectors are not evaluated, pass `nested: true` on a parent `ButtonGroup` containing nested groups and `outlined: true` on `ButtonGroupText` when bordered styling is needed.
