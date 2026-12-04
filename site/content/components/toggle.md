---
title: Toggle
description: A two-state button that can be either on or off.
section: Components
order: 110
---

<ComponentPreview name="toggle-demo" description="Interactive Toggle button with default and outline variants across sizes." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add toggle
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toggle" title="src/components/ui/toggle.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Toggle, ToggleSize, ToggleVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Toggle {
            variant: ToggleVariant::Outline,
            size: ToggleSize::Default,
            "Bold"
        }
    }
}
```

## Accessibility

`Toggle` wraps `monoxus::Toggle`, manages `aria-pressed` and `data-state="on" | "off"`, and supports `ToggleVariant` (`Default`, `Outline`), `ToggleSize` (`Default`, `Sm`, `Lg`), and `toggle_variants(variant, size, class)`. Provide an `aria-label` when rendering an icon-only toggle.
