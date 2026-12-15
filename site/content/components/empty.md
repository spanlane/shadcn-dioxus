---
title: Empty
description: Use the Empty component to display an empty state.
section: Components
order: 50
---

<ComponentPreview name="empty-demo" previewClassName="h-96 p-0" />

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

```rust showLineNumbers
use dioxus_icons::lucide::FolderCode;
use shadcn_dioxus::{Button, Empty, EmptyMediaVariant};
```

```rust showLineNumbers
rsx! {
    Empty::Root {
        Empty::Header {
            Empty::Media {
                variant: EmptyMediaVariant::Icon,
                FolderCode { class: "size-6", "aria-hidden": "true" }
            }
            Empty::Title { "No data" }
            Empty::Description { "No data found" }
        }
        Empty::Content {
            Button { "Add data" }
        }
    }
}
```

## Composition

Use the following composition to build an `Empty` state:

```text
Empty
├── EmptyHeader
│   ├── EmptyMedia
│   ├── EmptyTitle
│   └── EmptyDescription
└── EmptyContent
```

## Outline

Use the `border` utility class to create an outline empty state.

<ComponentPreview name="empty-outline" previewClassName="h-96 p-6 md:p-10" />

## Background

Use `bg-*` utility classes to add a subtle background surface to the empty state.

<ComponentPreview name="empty-background" previewClassName="h-96 p-0" />

## Avatar

Use `EmptyMedia` to display an avatar in the empty state.

<ComponentPreview name="empty-avatar" previewClassName="h-96 p-0" />

## Avatar Group

Use `EmptyMedia` to display an avatar group in the empty state.

<ComponentPreview name="empty-avatar-group" previewClassName="h-96 p-0" />

## InputGroup

You can place an `InputGroup` inside `EmptyContent` for search-oriented empty states.

<ComponentPreview name="empty-input-group" previewClassName="h-96 p-0" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="empty-rtl" direction="rtl" />

## API Reference

### Empty

The main container wrapping `EmptyHeader` and `EmptyContent`.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### EmptyHeader

Wraps the empty state media, title, and description.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### EmptyMedia

Displays an icon, avatar, or custom media element inside `EmptyHeader`.

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `EmptyMediaVariant` (`Default \| Icon`) | `EmptyMediaVariant::Default` |
| `class` | `Option<String>` | `None` |

### EmptyTitle

Displays the heading text of the empty state.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### EmptyDescription

Displays supporting guidance or inline links inside `EmptyHeader` or `EmptyContent`.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |

### EmptyContent

Displays primary actions, search inputs, or secondary links.

| Prop | Type | Default |
| --- | --- | --- |
| `class` | `Option<String>` | `None` |
