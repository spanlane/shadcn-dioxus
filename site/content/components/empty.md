---
title: Empty
description: Displays an empty state with optional media, title, description, and actions.
section: Components
order: 50
---

<ComponentPreview name="empty-demo" description="Empty state placeholder with icon media, heading, description, and action slot." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add empty
```

### Or copy the component source

<ComponentSource name="empty" title="src/components/ui/empty.rs" />

</Steps>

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
