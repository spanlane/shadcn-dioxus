---
title: Scroll Area
description: Augments native scroll functionality for custom, cross-browser styling.
section: Components
order: 240
---

<ComponentPreview name="scroll-area-demo" description="Scroll Area with custom styled vertical scrollbar over a list of tags." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add scroll-area
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="scroll-area" title="src/components/ui/scroll_area.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{ScrollArea, Separator};

#[component]
pub fn Example() -> Element {
    let tags = ["v1.2.0", "v1.1.0", "v1.0.0", "v0.9.0", "v0.8.0"];

    rsx! {
        ScrollArea { class: "h-48 w-48 rounded-md border",
            div { class: "p-4",
                for tag in tags {
                    div { class: "text-sm", "{tag}" }
                    Separator { class: "my-2" }
                }
            }
        }
    }
}
```

## Accessibility

`ScrollArea` wraps `monoxus::scroll_area` primitives (`ScrollAreaRoot`, `ScrollAreaViewport`, `ScrollBar`, and `ScrollAreaCorner`), preserving native keyboard scrolling (`ArrowUp`, `ArrowDown`, `PageUp`, `PageDown`, `Home`, `End`) and wheel/touch momentum. `ScrollBar` defaults to `ScrollAreaOrientation::Vertical` and can be added explicitly with `ScrollAreaOrientation::Horizontal` for horizontal overflow in both Web and Blitz Native.
