---
title: Button Group
description: A container that groups related buttons together with consistent styling.
section: Components
order: 135
---

<ComponentPreview name="button-group-demo" />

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

<Steps className="mb-0 pt-2">

<Step>Add the `Separator` component to your project.</Step>

`ButtonGroupSeparator` builds on `Separator`. Make sure `separator` is installed in your project.

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="button-group" title="src/components/ui/button_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonGroup, ButtonVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        ButtonGroup {
            Button { variant: ButtonVariant::Outline, "Button 1" }
            Button { variant: ButtonVariant::Outline, "Button 2" }
        }
    }
}
```

## Composition

Use the following composition to build a `ButtonGroup`:

```text
ButtonGroup
├── Button or Input
├── ButtonGroupSeparator
└── ButtonGroupText
```

## ButtonGroup vs ToggleGroup

- Use `ButtonGroup` when grouping buttons that perform actions.
- Use [Toggle Group](/docs/components/toggle-group) when grouping buttons that toggle pressed state.

## Orientation

Set the `orientation` prop to `ButtonGroupOrientation::Vertical` to stack buttons vertically.

<ComponentPreview name="button-group-orientation" />

## Size

Control button sizing using the `size` prop on individual `Button` children.

<ComponentPreview name="button-group-size" />

## Nested

Nest `ButtonGroup` components inside a parent `ButtonGroup { nested: true, .. }` to create visually separated clusters.

<ComponentPreview name="button-group-nested" />

## Separator

`ButtonGroupSeparator` visually divides buttons within a group.

Buttons with `ButtonVariant::Outline` do not need a separator because they already carry a border. Use `ButtonGroupSeparator` with solid or `ButtonVariant::Secondary` buttons to establish visual separation.

<ComponentPreview name="button-group-separator" />

## Split

Create a split button by pairing two buttons with a `ButtonGroupSeparator`.

<ComponentPreview name="button-group-split" />

## Input

Pair an `Input` with adjacent action buttons.

<ComponentPreview name="button-group-input" />

## Input Group

Combine `ButtonGroup` with `InputGroup` for rich messaging or toolbar controls.

<ComponentPreview name="button-group-input-group" />

## Dropdown Menu

Create a split action button paired with an interactive `DropdownMenu`.

<ComponentPreview name="button-group-dropdown" />

## Select

Pair a `Select` control with an `Input` and action button.

<ComponentPreview name="button-group-select" />

## Popover

Pair a primary button with a `Popover` trigger for contextual tasks.

<ComponentPreview name="button-group-popover" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="button-group-rtl" direction="rtl" />

## API Reference

### ButtonGroup

Container that groups related controls with joined borders and corners.

| Prop | Type | Default |
| --- | --- | --- |
| `orientation` | `ButtonGroupOrientation` (`Horizontal`, `Vertical`) | `ButtonGroupOrientation::Horizontal` |
| `nested` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### ButtonGroupSeparator

Visual divider between controls inside a `ButtonGroup`.

| Prop | Type | Default |
| --- | --- | --- |
| `orientation` | `SeparatorOrientation` (`Horizontal`, `Vertical`) | `SeparatorOrientation::Vertical` |
| `decorative` | `bool` | `true` |
| `class` | `Option<String>` | `None` |

### ButtonGroupText

Text or label segment styled to align inside a `ButtonGroup`.

| Prop | Type | Default |
| --- | --- | --- |
| `outlined` | `bool` | `false` |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` |
| `class` | `Option<String>` | `None` |

Use the `child` callback to render a custom element such as a `Label`:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{ButtonGroup, ButtonGroupText, Input, Label};

#[component]
pub fn ButtonGroupTextExample() -> Element {
    rsx! {
        ButtonGroup {
            ButtonGroupText {
                outlined: true,
                child: Callback::new(|attrs: Vec<Attribute>| {
                    rsx! {
                        Label { r#for: "group-name", attributes: attrs, "Text" }
                    }
                }),
            }
            Input { id: "group-name", placeholder: "Type something here..." }
        }
    }
}
```

## Accessibility

- `ButtonGroup` sets `role="group"` to expose grouped actions to assistive technologies.
- Use `Tab` to move focus across controls inside the group.
- Provide `aria-label` or `aria-labelledby` on `ButtonGroup` when the group represents a distinct toolbar or action set.
