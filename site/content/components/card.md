---
title: Card
description: Displays a card with header, content, and footer.
section: Components
order: 40
---

<ComponentPreview name="card-demo" previewClassName="h-[30rem]" />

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

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="card" title="src/components/ui/card.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Card { has_footer: true,
            CardHeader { has_action: true, has_description: true,
                CardTitle { "Card Title" }
                CardDescription { "Card Description" }
                CardAction { "Card Action" }
            }
            CardContent {
                p { "Card Content" }
            }
            CardFooter {
                p { "Card Footer" }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Card`:

```text
Card
├── CardHeader
│   ├── CardTitle
│   ├── CardDescription
│   └── CardAction
├── CardContent
└── CardFooter
```

## Size

Set `size: CardSize::Sm` for a more compact card layout with tighter padding and vertical rhythm.

<ComponentPreview name="card-small" previewClassName="h-96" />

## Image

Place a full-bleed cover image before `CardHeader` and set `has_cover: true` on `Card` to remove top padding above the image.

<ComponentPreview name="card-image" previewClassName="h-[32rem]" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="card-rtl" direction="rtl" previewClassName="h-[30rem]" />

## API Reference

### Card

Root container for card content.

| Prop | Type | Default |
| --- | --- | --- |
| `size` | `CardSize` (`Default`, `Sm`) | `CardSize::Default` |
| `has_cover` | `bool` | `false` |
| `has_footer` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### CardHeader

Header section holding a title, description, and optional trailing action.

| Prop | Type | Default |
| --- | --- | --- |
| `has_action` | `bool` | `false` |
| `has_description` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### CardTitle, CardDescription, CardAction, CardContent, CardFooter

Structural subcomponents accepting `class: Option<String>`, global HTML attributes, and `children`.

## Accessibility

- Uses semantic container structure and supports forwarding landmark roles or `aria-labelledby` attributes when a card represents a distinct region.
- Use `has_cover`, `has_footer`, `has_action`, and `has_description` when composing cover media, footers, or header actions so spacing and grid alignment remain consistent across all rendering targets.
