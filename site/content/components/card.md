---
title: Card
description: Displays a card with header, content, and footer.
section: Components
order: 40
---

<ComponentPreview name="card-demo" description="Card layout with header, title, description, action, content, and footer." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add card
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="card" title="src/components/ui/card.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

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
