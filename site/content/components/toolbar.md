---
title: Toolbar
description: A container for grouping a set of controls, such as buttons, toggle groups, links, and separators.
section: Components
order: 305
---

<ComponentPreview
  name="toolbar-demo"
  description="Interactive formatting toolbar with icon toggle groups, separators, buttons, and links."
/>

<Callout variant="note" icon="info" title="Registry Extension">
`Toolbar` is a first-class registry extension (`shadcn-dioxus add toolbar`) styled with semantic Tailwind v4 tokens so it adapts automatically across all registry styles and themes.
</Callout>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toolbar" title="src/components/ui/toolbar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{
    Toolbar, ToolbarButton, ToolbarLink, ToolbarSeparator, ToolbarToggleGroup,
    ToolbarToggleGroupMode, ToolbarToggleItem,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Toolbar {
            "aria-label": "Text formatting",
            ToolbarToggleGroup {
                r#type: ToolbarToggleGroupMode::Multiple,
                default_values: Some(vec!["bold".to_string()]),
                ToolbarToggleItem {
                    value: "bold",
                    "aria-label": "Toggle bold",
                    Bold {}
                }
                ToolbarToggleItem {
                    value: "italic",
                    "aria-label": "Toggle italic",
                    Italic {}
                }
                ToolbarToggleItem {
                    value: "underline",
                    "aria-label": "Toggle underline",
                    Underline {}
                }
            }
            ToolbarSeparator {}
            ToolbarButton {
                Save {}
                "Save"
            }
            ToolbarLink {
                href: "#api-reference",
                "API"
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Toolbar`:

```text
Toolbar
├── ToolbarToggleGroup
│   ├── ToolbarToggleItem
│   └── ToolbarToggleItem
├── ToolbarSeparator
├── ToolbarButton
└── ToolbarLink
```

## Formatting

Bind `values`/`on_values_change` (multiple selection) and `value`/`on_value_change` (single selection) to drive live formatting state from the toolbar.

<ComponentPreview name="toolbar-formatting" />

## Vertical

Pass `orientation: ToolbarOrientation::Vertical` to lay out toolbar controls in a vertical column with `ArrowUp`/`ArrowDown` roving focus.

<ComponentPreview name="toolbar-vertical" />

## Disabled

Pass `disabled: true` on individual `ToolbarButton`s, `ToolbarToggleItem`s, or an entire `ToolbarToggleGroup`; roving keyboard focus automatically skips disabled controls.

<ComponentPreview name="toolbar-disabled" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="toolbar-rtl" direction="rtl" />

## API Reference

### Toolbar

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `orientation` | `ToolbarOrientation` | `Horizontal` | Layout direction and arrow-key axis (`Horizontal` or `Vertical`). |
| `dir` | `Option<ToolbarDirection>` | Inherited | Reading direction (`Ltr` or `Rtl`) governing horizontal arrow keys. |
| `loop_focus` | `bool` | `true` | Wraps roving focus from the last control back to the first. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Custom child render callback receiving merged toolbar attributes. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged with the default toolbar container. |

### Subcomponents

| Component | Key Props | Description |
| --- | --- | --- |
| `ToolbarButton` | `disabled`, `value`, `on_click`, `child`, `class` | Action button participating in toolbar roving focus. |
| `ToolbarLink` | `href`, `target`, `rel`, `download`, `on_click`, `child`, `class` | Anchor link participating in toolbar roving focus. |
| `ToolbarSeparator` | `decorative: bool`, `child`, `class` | Visual or semantic separator whose orientation adapts to the parent toolbar. |
| `ToolbarToggleGroup` | `r#type: ToolbarToggleGroupMode`, `value` / `default_value` / `on_value_change`, `values` / `default_values` / `on_values_change`, `disabled` | Single- or multiple-selection toggle group embedded inside the toolbar. |
| `ToolbarToggleItem` | `value: String`, `disabled`, `on_click`, `child`, `class` | Toggleable item inside a `ToolbarToggleGroup`. |

## Accessibility

`Toolbar` exposes `role="toolbar"` and manages a single tab stop with roving keyboard focus across buttons, links, and toggle items using `ArrowLeft`/`ArrowRight` (or `ArrowUp`/`ArrowDown` when vertical), `Home`, and `End`. Always provide an `aria-label` on `Toolbar` when multiple toolbars appear on a page and on every icon-only button or toggle item.
