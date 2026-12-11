---
title: Toggle
description: A two-state button that can be either on or off.
section: Components
order: 110
---

<ComponentPreview
  name="toggle-demo"
  description="Interactive bookmark toggle button with pressed icon state."
/>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toggle" title="src/components/ui/toggle.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::icons::Bold;
use shadcn_dioxus::{Toggle, ToggleVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Toggle {
            variant: ToggleVariant::Outline,
            "aria-label": "Toggle bold",
            Bold {}
        }
    }
}
```

## Outline

Use `variant: ToggleVariant::Outline` for a bordered toggle style.

<ComponentPreview name="toggle-outline" />

## With Text

Combine an icon and text label inside `Toggle`.

<ComponentPreview name="toggle-with-text" />

## Size

Use the `size` prop (`ToggleSize::Sm`, `ToggleSize::Default`, or `ToggleSize::Lg`) to adjust the toggle dimensions.

<ComponentPreview name="toggle-size" />

## Disabled

Pass `disabled: true` to prevent interaction.

<ComponentPreview name="toggle-disabled" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="toggle-rtl" direction="rtl" />

## API Reference

### Toggle

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `ToggleVariant` | `Default` | Visual style (`Default` or `Outline`). |
| `size` | `ToggleSize` | `Default` | Control size (`Sm`, `Default`, or `Lg`). |
| `pressed` | `Option<bool>` | `None` | Controlled pressed state. |
| `default_pressed` | `bool` | `false` | Initial uncontrolled pressed state. |
| `on_pressed_change` | `Option<EventHandler<bool>>` | `None` | Fired whenever the pressed state changes. |
| `disabled` | `bool` | `false` | Prevents user interaction and removes the toggle from tab order. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Custom child render callback receiving merged toggle attributes. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged with `toggle_variants`. |

## Accessibility

`Toggle` renders a `<button>` with `aria-pressed="true" | "false"` and `data-state="on" | "off"`, toggled via `Space` or `Enter`. Always provide a descriptive `aria-label` when rendering an icon-only toggle so screen readers announce its action.
