---
title: Empty
description: Displays an empty state with optional media, title, description, and actions.
section: Components
order: 50
---

<ComponentPreview name="empty-demo" description="Empty state placeholder with icon media, heading, description, and action slot." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add empty
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="empty" title="src/components/ui/empty.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Empty {
            EmptyHeader {
                EmptyMedia { variant: EmptyMediaVariant::Icon, "!" }
                EmptyTitle { "No results found" }
                EmptyDescription { "Try adjusting your search or filter criteria." }
            }
            EmptyContent { "Create your first item to get started." }
        }
    }
}
```

## Accessibility

`Empty` composes semantic container slots (`EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent`) with `data-slot` attributes and supports `EmptyMediaVariant::Default` and `EmptyMediaVariant::Icon`.
