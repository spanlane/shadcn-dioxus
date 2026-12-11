---
title: Tooltip
description: A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.
section: Components
order: 265
---

<ComponentPreview
  name="tooltip-demo"
  description="Tooltip wrapped in TooltipProvider showing contextual help on hover or focus."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

<Steps className="mb-0 pt-2">

<Step>Run the following command:</Step>

```bash
shadcn-dioxus add tooltip
```

<Step>Add `TooltipProvider` to the root of your application.</Step>

```rust title="src/main.rs" showLineNumbers {2,8}
use dioxus::prelude::*;
use shadcn_dioxus::TooltipProvider;

#[component]
fn App() -> Element {
    rsx! {
        TooltipProvider {
            // Your application routes and content
        }
    }
}
```

</Steps>

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="tooltip" title="src/components/ui/tooltip.rs" />

<Step>Update the import paths to match your project setup.</Step>

<Step>Add `TooltipProvider` to the root of your application.</Step>

```rust title="src/main.rs" showLineNumbers {2,8}
use dioxus::prelude::*;
use shadcn_dioxus::TooltipProvider;

#[component]
fn App() -> Element {
    rsx! {
        TooltipProvider {
            // Your application routes and content
        }
    }
}
```

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Use `TooltipTrigger`'s `child` callback when pairing with a `Button` so the trigger merges its attributes onto the button instead of rendering a nested `<button>`.

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Tooltip, TooltipContent, TooltipTrigger};

#[component]
pub fn Example() -> Element {
    rsx! {
        Tooltip {
            TooltipTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Hover"
                        }
                    }
                }),
            }
            TooltipContent {
                p { "Add to library" }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Tooltip`:

```text
TooltipProvider
└── Tooltip
    ├── TooltipTrigger
    └── TooltipContent
```

## Side

Use the `side` prop (`TooltipSide::Left`, `Top`, `Bottom`, `Right`) on `TooltipContent` to control placement.

<ComponentPreview name="tooltip-sides" />

## With Keyboard Shortcut

Combine `TooltipContent` with `Kbd` to display shortcuts alongside icon buttons.

<ComponentPreview name="tooltip-kbd" />

## Disabled Button

Wrap a disabled `Button` inside a focusable `<span>` via `TooltipTrigger`'s `child` callback so hover and keyboard focus still reveal the tooltip.

<ComponentPreview name="tooltip-disabled" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="tooltip-rtl" direction="rtl" />

## API Reference

### TooltipProvider

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `delay_duration` | `u64` | `0` | Delay in milliseconds before opening a tooltip on hover. |
| `skip_delay_duration` | `u64` | `300` | Grace period in milliseconds when moving between sibling tooltips. |
| `disable_hoverable_content` | `bool` | `false` | Closes the tooltip immediately when the pointer leaves the trigger. |
| `close_on_trigger_click` | `bool` | `true` | Closes the tooltip when the trigger is clicked. |

### Tooltip

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `open` / `default_open` | `Option<bool>` / `bool` | `None` / `false` | Controlled or initial open state. |
| `on_open_change` | `Option<EventHandler<bool>>` | `None` | Fired whenever the open state changes. |
| `disabled` | `bool` | `false` | Suppresses opening on hover or focus without unmounting the trigger. |
| `delay_duration` | `Option<u64>` | Inherited | Per-tooltip override for hover open delay. |

### TooltipTrigger

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Merges trigger event handlers and ARIA attributes onto a custom interactive element such as `Button`. |
| `disabled` | `bool` | `false` | Disables the default rendered trigger button. |
| `class` | `Option<String>` | `None` | Additional CSS classes for the default trigger element. |

### TooltipContent

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `side` | `TooltipSide` | `Top` | Preferred placement side (`Top`, `Right`, `Bottom`, `Left`). |
| `side_offset` | `f32` | `0.0` | Distance in pixels between the trigger and the tooltip content. |
| `align` | `TooltipAlign` | `Center` | Alignment along the side axis (`Start`, `Center`, `End`). |
| `align_offset` | `f32` | `0.0` | Pixel offset along the alignment axis. |
| `avoid_collisions` | `bool` | `true` | Automatically flips or shifts to remain within the viewport. |
| `hidden` | `bool` | `false` | Hides the tooltip surface while keeping its trigger mounted. |

## Accessibility

`Tooltip` links `TooltipTrigger` and `TooltipContent` via `aria-describedby` and assigns `role="tooltip"` to the floating popup. Tooltips open on both pointer hover and keyboard focus and dismiss immediately when `Escape` is pressed. Avoid placing interactive controls inside `TooltipContent`; use `Popover` for interactive floating content.
