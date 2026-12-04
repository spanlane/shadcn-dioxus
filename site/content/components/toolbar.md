---
title: Toolbar
description: A container for grouping a set of controls, such as buttons, toggle groups, links, and separators.
section: Components
order: 305
---

<ComponentPreview name="toolbar-demo" description="Interactive formatting toolbar with action buttons, toggle groups, separators, and links." />

> **Note:** `Toolbar` is a Monoxus-native registry extension (`shadcn-dioxus add toolbar`) styled with Tailwind v4 semantic tokens so it adapts across all registry styles.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add toolbar
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toolbar" title="src/components/ui/toolbar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Toolbar, ToolbarButton, ToolbarLink, ToolbarSeparator, ToolbarToggleGroup,
    ToolbarToggleGroupMode, ToolbarToggleItem,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Toolbar {
            ToolbarButton { "Undo" }
            ToolbarSeparator {}
            ToolbarToggleGroup {
                r#type: ToolbarToggleGroupMode::Multiple,
                default_values: vec!["bold".to_string()],
                ToolbarToggleItem { value: "bold", "B" }
                ToolbarToggleItem { value: "italic", "I" }
                ToolbarToggleItem { value: "underline", "U" }
            }
            ToolbarSeparator { decorative: true }
            ToolbarLink { href: "#help", "Help" }
        }
    }
}
```

## Parts & Props

- `Toolbar`: Root container (`data-slot="toolbar"`). Accepts `orientation: ToolbarOrientation` (default `Horizontal`), `dir: Option<ToolbarDirection>`, `loop_focus: bool` (default `true`), `id`, `class`, `style`, `child`, and `children`.
- `ToolbarButton`: Action button (`data-slot="toolbar-button"`). Accepts `disabled`, `value`, `on_click`, `on_key_down`, `on_mounted`, `id`, `class`, `style`, `child`, and `children`.
- `ToolbarLink`: Navigation link (`data-slot="toolbar-link"`). Accepts `href`, `target`, `rel`, `download`, `value`, `on_click`, `on_key_down`, `on_mounted`, `id`, `class`, `style`, `child`, and `children`.
- `ToolbarSeparator`: Divider (`data-slot="toolbar-separator"`). Accepts `decorative: bool` (default `false`), `on_mounted`, `id`, `class`, `style`, and `child`.
- `ToolbarToggleGroup`: Single- or multi-select toggle group (`data-slot="toolbar-toggle-group"`). Accepts `r#type: ToolbarToggleGroupMode`, `value` / `default_value` / `on_value_change` (single), `values` / `default_values` / `on_values_change` (multiple), `disabled`, `role`, `id`, `class`, `style`, `child`, and `children`.
- `ToolbarToggleItem`: Toggleable item (`data-slot="toolbar-toggle-item"`). Requires `value: String`; accepts `disabled`, `on_click`, `on_key_down`, `on_mounted`, `id`, `class`, `style`, `child`, and `children`.

## Accessibility

`Toolbar` wraps `monoxus::toolbar` primitives, exposing `role="toolbar"` and roving keyboard focus across buttons, links, and toggle items (`ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `Home`, and `End`) with optional focus looping via `loop_focus`.
