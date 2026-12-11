---
title: Breadcrumb
description: Displays the path to the current resource using a hierarchy of links.
section: Components
order: 25
---

<ComponentPreview
  name="breadcrumb-demo"
  previewClassName="p-2"
  description="Hierarchical Breadcrumb trail with interactive ellipsis menu, links, and current page."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add breadcrumb
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="breadcrumb" title="src/components/ui/breadcrumb.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "/", "Home" }
                }
                BreadcrumbSeparator {}
                BreadcrumbItem {
                    BreadcrumbLink { href: "/components", "Components" }
                }
                BreadcrumbSeparator {}
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Breadcrumb`:

```text
Breadcrumb
└── BreadcrumbList
    ├── BreadcrumbItem
    │   └── BreadcrumbLink
    ├── BreadcrumbSeparator
    ├── BreadcrumbItem
    │   └── BreadcrumbLink
    ├── BreadcrumbSeparator
    └── BreadcrumbItem
        └── BreadcrumbPage
```

## Basic

A basic breadcrumb trail with a home link, a components link, and the current page.

<ComponentPreview name="breadcrumb-basic" />

## Custom separator

Pass custom children to `BreadcrumbSeparator` to replace the default chevron separator icon.

<ComponentPreview name="breadcrumb-separator" />

## Dropdown

Compose `BreadcrumbItem` with [`DropdownMenu`](/docs/components/dropdown-menu) to expose sibling destinations inline.

<ComponentPreview name="breadcrumb-dropdown" />

## Collapsed

Use `BreadcrumbEllipsis` to represent collapsed intermediate levels in long trails.

<ComponentPreview name="breadcrumb-ellipsis" previewClassName="p-2" />

## Link component

Use the `child` callback on `BreadcrumbLink` to render a custom `<a>` element or your routing library's `Link` component.

<ComponentPreview name="breadcrumb-link" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="breadcrumb-rtl"
  direction="rtl"
  previewClassName="p-2"
/>

## API Reference

### Breadcrumb

Root `<nav aria-label="breadcrumb">` landmark wrapping the breadcrumb list.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the `<nav>` element. |

### BreadcrumbList

Ordered `<ol>` list container for breadcrumb items and separators.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the `<ol>` element. |

### BreadcrumbItem

Individual `<li>` item container inside `BreadcrumbList`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the `<li>` element. |

### BreadcrumbLink

Navigable link inside a `BreadcrumbItem`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `href` | `Option<String>` | `None` | Destination URL forwarded onto `<a>` or the polymorphic `child`. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for a custom `<a>` or router `Link`. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the link element. |

### BreadcrumbPage

Non-interactive label representing the active page (`aria-current="page"`).

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the `<span>` element. |

### BreadcrumbSeparator

Visual separator between items. Renders a chevron icon (automatically mirrored in RTL) when no custom children are provided.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `children` | `Option<Element>` | `None` | Optional custom separator icon or character. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the `<li>` separator. |

### BreadcrumbEllipsis

Collapsed indicator for truncated intermediate breadcrumb items.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the indicator `<span>`. |

## Accessibility

`Breadcrumb` renders a `<nav aria-label="breadcrumb">` landmark around an ordered `<ol>` list. `BreadcrumbPage` sets `aria-current="page"` and `aria-disabled="true"` to mark the active location without making it focusable, while `BreadcrumbSeparator` is hidden from assistive technology via `aria-hidden="true"`. When wrapping `BreadcrumbEllipsis` in an interactive `DropdownMenu`, place it inside a `<button>` with a screen-reader label such as `"Toggle menu"`.
