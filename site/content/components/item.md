---
title: Item
description: A versatile component for displaying content with media, title, description, and actions.
section: Components
order: 165
---

<ComponentPreview name="item-demo" />

The `Item` component is a flexible flex container for rows combining media, titles, descriptions, and actions. Group related rows inside `ItemGroup` to build structured lists.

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

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Make sure the `separator` component is installed in your project.</Step>

```bash
shadcn-dioxus add separator
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="item" title="src/components/ui/item.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use dioxus_icons::lucide::Inbox;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemMedia,
    ItemMediaVariant, ItemTitle, ItemVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Item {
            variant: ItemVariant::Outline,
            ItemMedia {
                variant: ItemMediaVariant::Icon,
                has_description: true,
                Inbox { class: "size-4", "aria-hidden": "true" }
            }
            ItemContent {
                ItemTitle { "Title" }
                ItemDescription { "Description" }
            }
            ItemActions {
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Action" }
            }
        }
    }
}
```

## Composition

Use the following composition to build an `Item`:

```text
ItemGroup
└── Item
    ├── ItemHeader
    ├── ItemMedia
    ├── ItemContent
    │   ├── ItemTitle
    │   └── ItemDescription
    ├── ItemActions
    └── ItemFooter
```

## Item vs Field

Use [Field](/docs/components/field) when displaying a form control such as an input, checkbox, radio group, or select.

Use `Item` when displaying structured content such as a title, description, media, and row actions.

## Variant

Use the `variant` prop (`ItemVariant::Default`, `ItemVariant::Outline`, `ItemVariant::Muted`) to change the visual style of the item.

<ComponentPreview name="item-variant" previewClassName="h-96" />

## Size

Use the `size` prop (`ItemSize::Default`, `ItemSize::Sm`, `ItemSize::Xs`) to adjust row density.

<ComponentPreview name="item-size" previewClassName="h-96" />

## Icon

Use `ItemMedia` with `variant: ItemMediaVariant::Icon` to display an icon.

<ComponentPreview name="item-icon" />

## Avatar

Use `ItemMedia` (default variant `ItemMediaVariant::Default`) to display an `Avatar` or avatar stack.

<ComponentPreview name="item-avatar" />

## Image

Use `ItemMedia` with `variant: ItemMediaVariant::Image` to display a thumbnail image.

<ComponentPreview name="item-image" />

## Group

Use `ItemGroup` to group related items together.

<ComponentPreview name="item-group" previewClassName="h-96" />

## Header

Use `ItemHeader` to add a full-width header (such as a cover image) above the item content.

<ComponentPreview name="item-header" previewClassName="h-96" />

## Link

Use the `child` callback to render the entire item as a link so hover and focus styles apply directly to the anchor element.

<ComponentPreview name="item-link" />

```rust showLineNumbers
Item {
    variant: ItemVariant::Outline,
    child: Callback::new(move |attrs: Vec<Attribute>| {
        rsx! {
            a {
                href: "/dashboard",
                ..attrs,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Dashboard" }
                    ItemDescription { "Overview of your account and activity." }
                }
            }
        }
    }),
}
```

## Dropdown

<ComponentPreview name="item-dropdown" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="item-rtl" direction="rtl" />

## Accessibility

`ItemGroup` renders with `role="list"`, and `ItemSeparator` renders a horizontal separator between entries. When an entire row navigates to another route or external resource, pass a `child` callback returning an `<a>` element so keyboard focus and screen-reader link semantics apply cleanly across the full row.

## API Reference

### Item

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `ItemVariant` (`Default \| Outline \| Muted`) | `ItemVariant::Default` |
| `size` | `ItemSize` (`Default \| Sm \| Xs`) | `ItemSize::Default` |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` |
| `class` | `Option<String>` | `None` |

### ItemGroup

| Prop | Type | Default |
| --- | --- | --- |
| `size` | `Option<ItemSize>` | `None` |
| `class` | `Option<String>` | `None` |

### ItemSeparator

| Prop | Type | Default |
| --- | --- | --- |
| `orientation` | `SeparatorOrientation` | `SeparatorOrientation::Horizontal` |
| `decorative` | `bool` | `true` |
| `class` | `Option<String>` | `None` |

### ItemMedia

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `ItemMediaVariant` (`Default \| Icon \| Image`) | `ItemMediaVariant::Default` |
| `has_description` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### ItemContent, ItemTitle, ItemDescription, ItemActions, ItemHeader, ItemFooter

Each slot accepts `class: Option<String>`, standard global HTML attributes, and `children: Element`.
