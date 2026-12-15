---
title: Toolbar
description: A container for grouping a set of controls, such as buttons, toggle groups, links, and separators.
section: Components
order: 305
links:
  doc: monoxus:toolbar
  api: monoxus:toolbar#api-reference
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
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{Toolbar, ToolbarToggleGroupMode};
```

```rust showLineNumbers
rsx! {
    Toolbar::Root {
        "aria-label": "Text formatting",
        Toolbar::ToggleGroup {
            r#type: ToolbarToggleGroupMode::Multiple,
            default_values: Some(vec!["bold".to_string()]),
            Toolbar::ToggleItem {
                value: "bold",
                "aria-label": "Toggle bold",
                Bold {}
            }
            Toolbar::ToggleItem {
                value: "italic",
                "aria-label": "Toggle italic",
                Italic {}
            }
            Toolbar::ToggleItem {
                value: "underline",
                "aria-label": "Toggle underline",
                Underline {}
            }
        }
        Toolbar::Separator {}
        Toolbar::Button {
            Save {}
            "Save"
        }
        Toolbar::Link {
            href: "#api-reference",
            "API"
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
