---
title: Tooltip
description: A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.
section: Components
order: 265
---

<ComponentPreview name="tooltip-demo" description="Tooltip wrapped in TooltipProvider showing contextual help on hover or focus." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add tooltip
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="tooltip" title="src/components/ui/tooltip.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger};

#[component]
pub fn Example() -> Element {
    rsx! {
        TooltipProvider {
            Tooltip {
                TooltipTrigger {
                    Button { variant: ButtonVariant::Outline, "Hover" }
                }
                TooltipContent { "Add to library" }
            }
        }
    }
}
```

## Accessibility

`Tooltip` wraps `monoxus::tooltip` primitives with `role="tooltip"` and deterministic `aria-describedby` wiring between `TooltipTrigger` and `TooltipContent`, opening on both pointer hover and keyboard focus and dismissing on `Escape`. `TooltipProvider` defaults to `delay_duration = 0` for responsive feedback, and `TooltipContent` preserves `FloatingContentChildProps` (default `side_offset = 0.0` with `TooltipArrow`) for consistent placement across Web and Blitz Native.
