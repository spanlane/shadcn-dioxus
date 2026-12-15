---
title: Hover Card
description: For sighted users to preview content available behind a link.
section: Components
order: 220
links:
  doc: monoxus:hover-card
  api: monoxus:hover-card#api-reference
---

<ComponentPreview name="hover-card-demo" previewClassName="h-80" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add hover-card
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="hover-card" title="src/components/ui/hover_card.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Button, ButtonVariant, HoverCard};
```

```rust showLineNumbers
rsx! {
    HoverCard::Root {
        HoverCard::Trigger {
            child: Callback::new(move |attrs: Vec<Attribute>| {
                rsx! {
                    Button {
                        variant: ButtonVariant::Link,
                        attributes: attrs,
                        "@dioxus"
                    }
                }
            }),
        }
        HoverCard::Content {
            "Fullstack Rust framework for web, desktop, and mobile apps."
        }
    }
}
```

## Composition

Use the following composition to build a `HoverCard`:

```text
HoverCard
├── HoverCardTrigger
└── HoverCardContent
```

## Trigger Delays

Use `open_delay` and `close_delay` (in milliseconds) on `HoverCard` to control when the card opens and closes.

```rust showLineNumbers
HoverCard {
    open_delay: 100,
    close_delay: 200,
    HoverCardTrigger {
        child: Callback::new(move |attrs: Vec<Attribute>| {
            rsx! { Button { variant: ButtonVariant::Link, attributes: attrs, "Hover" } }
        }),
    }
    HoverCardContent { "Content" }
}
```

## Positioning

Use the `side` and `align` props on `HoverCardContent` to control placement.

```rust showLineNumbers
HoverCard {
    HoverCardTrigger {
        child: Callback::new(move |attrs: Vec<Attribute>| {
            rsx! { Button { variant: ButtonVariant::Link, attributes: attrs, "Hover" } }
        }),
    }
    HoverCardContent {
        side: HoverCardSide::Top,
        align: HoverCardAlign::Start,
        "Content"
    }
}
```

## Basic

<ComponentPreview name="hover-card-demo" previewClassName="h-80" />

## Sides

<ComponentPreview name="hover-card-sides" previewClassName="h-[22rem]" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="hover-card-rtl" direction="rtl" previewClassName="h-80" />
