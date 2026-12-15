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
use shadcn_dioxus::Card;
```

```rust showLineNumbers
rsx! {
    Card::Root { has_footer: true,
        Card::Header { has_action: true, has_description: true,
            Card::Title { "Card Title" }
            Card::Description { "Card Description" }
            Card::Action { "Card Action" }
        }
        Card::Content {
            p { "Card Content" }
        }
        Card::Footer {
            p { "Card Footer" }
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
