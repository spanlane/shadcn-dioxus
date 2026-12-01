---
title: Card
description: Displays a card with header, content, and footer.
section: Components
order: 40
---

<ComponentPreview name="card-demo" description="Card layout with header, title, description, action, content, and footer." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add card
```

### Or copy the component source

<ComponentSource name="card" title="src/components/ui/card.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardSize, CardTitle,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Card { size: CardSize::Default, has_footer: true,
            CardHeader { has_action: true, has_description: true,
                CardTitle { "Project Overview" }
                CardDescription { "Deploy your new project in one click." }
                CardAction { "Settings" }
            }
            CardContent { "Card body content." }
            CardFooter { "Updated just now" }
        }
    }
}
```

## Accessibility

For Blitz Native compatibility where CSS `:has()` and `@container` selectors are not evaluated, pass `has_cover: true` or `has_footer: true` on `Card`, and `has_action: true` or `has_description: true` on `CardHeader` when those slots are present.
