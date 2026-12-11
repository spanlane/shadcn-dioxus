---
title: Toggle Group
description: A set of two-state buttons that can be toggled on or off in single or multiple selection mode.
section: Components
order: 195
---

<ComponentPreview
  name="toggle-group-demo"
  description="Multiple-selection toggle group with formatting icons."
/>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the peer `toggle` component if you have not already:</Step>

```bash
shadcn-dioxus add toggle
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toggle-group" title="src/components/ui/toggle_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{
    ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleSize, ToggleVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        ToggleGroup {
            r#type: ToggleGroupMode::Multiple,
            variant: Some(ToggleVariant::Outline),
            size: Some(ToggleSize::Default),
            spacing: 2,
            ToggleGroupItem {
                value: "bold",
                "aria-label": "Toggle bold",
                Bold {}
            }
            ToggleGroupItem {
                value: "italic",
                "aria-label": "Toggle italic",
                Italic {}
            }
            ToggleGroupItem {
                value: "underline",
                "aria-label": "Toggle underline",
                Underline {}
            }
        }
    }
}
```

## Composition

Use the following composition to build a `ToggleGroup`:

```text
ToggleGroup
├── ToggleGroupItem
└── ToggleGroupItem
```

## Outline

Pass `variant: Some(ToggleVariant::Outline)` for a bordered toggle group.

<ComponentPreview name="toggle-group-outline" />

## Single

Use `r#type: ToggleGroupMode::Single` with `value` and `on_value_change` for mutually exclusive choices.

<ComponentPreview name="toggle-group-single" />

## Size

Pass `size: Some(ToggleSize::Sm | Default | Lg)` on `ToggleGroup` to size all nested items consistently.

<ComponentPreview name="toggle-group-size" />

## Spacing

Use `spacing: 0` to connect outline items seamlessly, or increase `spacing` (default `2`) to separate items with a gap.

<ComponentPreview name="toggle-group-spacing" />

## Vertical

Set `orientation: ToggleGroupOrientation::Vertical` to stack toggle items vertically with `ArrowUp`/`ArrowDown` navigation.

<ComponentPreview name="toggle-group-vertical" />

## Disabled

Pass `disabled: true` on `ToggleGroup` (or an individual `ToggleGroupItem`) to disable interaction.

<ComponentPreview name="toggle-group-disabled" />

## Custom

Compose `ToggleGroup` inside a `Field` to build rich custom selectors such as a font-weight picker.

<ComponentPreview
  name="toggle-group-custom"
  previewClassName="*:data-[slot=field]:max-w-xs"
/>

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="toggle-group-rtl" direction="rtl" />

## API Reference

### ToggleGroup

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `r#type` | `ToggleGroupMode` | `Single` | Selection mode (`Single` or `Multiple`). |
| `variant` | `Option<ToggleVariant>` | `None` | Shared visual style inherited by items (`Default` or `Outline`). |
| `size` | `Option<ToggleSize>` | `None` | Shared size inherited by items (`Sm`, `Default`, or `Lg`). |
| `spacing` | `u32` | `2` | Gap scale between items (`0` joins outline borders seamlessly). |
| `value` / `default_value` | `Option<String>` | `None` | Controlled or initial selected item in `Single` mode. |
| `on_value_change` | `Option<EventHandler<String>>` | `None` | Fired when the selected value changes in `Single` mode. |
| `values` / `default_values` | `Option<Vec<String>>` | `None` | Controlled or initial selected items in `Multiple` mode. |
| `on_values_change` | `Option<EventHandler<Vec<String>>>` | `None` | Fired when the selected values change in `Multiple` mode. |
| `orientation` | `ToggleGroupOrientation` | `Horizontal` | Layout axis and arrow-key direction (`Horizontal` or `Vertical`). |
| `disabled` | `bool` | `false` | Disables all items in the group. |
| `roving_focus` / `loop_focus` | `bool` | `true` | Enables roving tabindex keyboard focus and end-to-end wrapping. |
| `dir` | `Option<Direction>` | Inherited | Reading direction (`Ltr` or `Rtl`) governing horizontal arrow keys. |

### ToggleGroupItem

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `String` | Required | Unique identifier toggled when activated. |
| `variant` | `ToggleVariant` | Inherited | Fallback visual style when the parent group does not specify `variant`. |
| `size` | `ToggleSize` | Inherited | Fallback size when the parent group does not specify `size`. |
| `disabled` | `bool` | `false` | Disables this individual item. |

## Accessibility

`ToggleGroup` exposes `role="group"` with `aria-pressed` in multiple-selection mode and `role="radio"` / `aria-checked` in single-selection mode. Roving keyboard focus allows stepping across items with `ArrowLeft`/`ArrowRight` (or `ArrowUp`/`ArrowDown` when vertical), `Home`, and `End`. Always provide an `aria-label` on icon-only `ToggleGroupItem`s.
