---
title: Toggle Group
description: A set of two-state buttons that can be toggled on or off in single or multiple selection mode.
section: Components
order: 195
---

<ComponentPreview name="toggle-group-demo" description="Single and multiple ToggleGroup controls with variant, size, and spacing options." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add toggle-group
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toggle-group" title="src/components/ui/toggle_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleSize, ToggleVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        ToggleGroup {
            mode: ToggleGroupMode::Multiple,
            variant: ToggleVariant::Outline,
            size: ToggleSize::Default,
            spacing: 2,
            ToggleGroupItem { value: "bold", "B" }
            ToggleGroupItem { value: "italic", "I" }
            ToggleGroupItem { value: "underline", "U" }
        }
    }
}
```

## Accessibility

`ToggleGroup` and `ToggleGroupItem` wrap `monoxus::toggle_group` primitives with `role="group"`, `aria-pressed` (multiple mode) or `role="radio"` / `aria-checked` (single mode), and roving keyboard navigation. `ToggleGroup` shares `variant`, `size`, `spacing` (default `2`), and `orientation` through `ToggleGroupContext` and emits both `--gap` and a Blitz Native gap fallback so item spacing renders consistently without CSS custom-property gaps.
