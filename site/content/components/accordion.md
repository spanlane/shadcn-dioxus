---
title: Accordion
description: A vertically stacked set of interactive headings that each reveal a section of content.
section: Components
order: 120
---

<ComponentPreview name="accordion-demo" description="Single collapsible Accordion with expandable FAQ items." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add accordion
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="accordion" title="src/components/ui/accordion.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Accordion {
            mode: AccordionMode::Single,
            collapsible: true,
            default_value: vec!["item-1".to_string()],
            AccordionItem { value: "item-1",
                AccordionTrigger { "Is it accessible?" }
                AccordionContent { "Yes. It adheres to the WAI-ARIA design pattern." }
            }
            AccordionItem { value: "item-2",
                AccordionTrigger { "Is it styled?" }
                AccordionContent { "Yes. It ships with default styles that match your theme." }
            }
        }
    }
}
```

## Accessibility

`Accordion` wraps `monoxus::accordion` primitives, wiring deterministic `aria-expanded`, `aria-controls`, and `aria-labelledby` relationships across `AccordionHeader`, `AccordionTrigger`, and `AccordionContent`. Supports full roving keyboard navigation (`ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, and `Space`). `AccordionTrigger` renders dual chevron icons toggled via `data-state="open"|"closed"` for consistent rendering in both Web and Blitz Native.
