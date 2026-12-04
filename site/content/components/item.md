---
title: Item
description: A versatile list item container for displaying media, title, description, and actions.
section: Components
order: 165
---

<ComponentPreview name="item-demo" description="ItemGroup with outlined and muted Item rows, media icons, descriptions, actions, and separators." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add item
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="item" title="src/components/ui/item.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemGroup,
    ItemMedia, ItemMediaVariant, ItemSeparator, ItemSize, ItemTitle, ItemVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        ItemGroup { size: Some(ItemSize::Default),
            Item { variant: ItemVariant::Outline, size: ItemSize::Default,
                ItemMedia { variant: ItemMediaVariant::Icon, has_description: true, "DB" }
                ItemContent {
                    ItemTitle { "Primary Database" }
                    ItemDescription { "PostgreSQL 16 · us-east-1" }
                }
                ItemActions {
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Manage" }
                }
            }
            ItemSeparator {}
        }
    }
}
```

## Accessibility

`ItemGroup` renders with `role="list"` and `ItemSeparator` wraps `Separator` with horizontal orientation by default. `Item` supports polymorphic `child` rendering when an entire row should be an interactive link or button. For Blitz Native compatibility where CSS `:has()` selectors are not evaluated, pass `has_description: true` on `ItemMedia` to align the media slot with multi-line descriptions, and pass `size: Some(ItemSize::...)` on `ItemGroup` for consistent group spacing.
