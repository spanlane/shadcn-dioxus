---
title: Tooltip
description: A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.
section: Components
order: 265
links:
  doc: monoxus:tooltip
  api: monoxus:tooltip#api-reference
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
use shadcn_dioxus::{Button, ButtonVariant, Tooltip};
```

```rust showLineNumbers
rsx! {
    Tooltip::Root {
        Tooltip::Trigger {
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
        Tooltip::Content {
            p { "Add to library" }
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
