---
title: Popover
description: Displays rich content in a portal, triggered by a button.
section: Components
order: 235
---

<ComponentPreview name="popover-demo" description="Interactive Popover with header, title, description, and form controls." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add popover
```

### Or copy the component source

<ComponentSource name="popover" title="src/components/ui/popover.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle,
    PopoverTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Popover {
            PopoverTrigger { "Open popover" }
            PopoverContent {
                PopoverHeader {
                    PopoverTitle { "Dimensions" }
                    PopoverDescription { "Set the dimensions for the layer." }
                }
            }
        }
    }
}
```

## Accessibility

`Popover` wraps `monoxus::popover` primitives, wiring `aria-haspopup="dialog"`, `aria-expanded`, and `aria-controls` between `PopoverTrigger` and `PopoverContent`, with automatic focus return on `Escape` or outside-click dismissal. `PopoverContent` preserves `FloatingContentChildProps` (default `align = Center`, `side_offset = 4.0`) for consistent floating placement in both Web and Blitz Native.
