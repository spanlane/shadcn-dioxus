---
title: Pagination
description: Pagination with page navigation, next and previous links.
section: Components
order: 290
---

<ComponentPreview name="pagination-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add pagination
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="pagination" title="src/components/ui/pagination.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Pagination {
            PaginationContent {
                PaginationItem {
                    PaginationPrevious { href: "#" }
                }
                PaginationItem {
                    PaginationLink { href: "#", "1" }
                }
                PaginationItem {
                    PaginationLink { href: "#", is_active: true, "2" }
                }
                PaginationItem {
                    PaginationLink { href: "#", "3" }
                }
                PaginationItem {
                    PaginationEllipsis {}
                }
                PaginationItem {
                    PaginationNext { href: "#" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition for static link-based `Pagination`:

```text
Pagination
└── PaginationContent
    ├── PaginationItem
    │   └── PaginationPrevious
    ├── PaginationItem
    │   └── PaginationLink
    ├── PaginationItem
    │   └── PaginationEllipsis
    └── PaginationItem
        └── PaginationNext
```

## Simple

A simple pagination bar with only page numbers.

<ComponentPreview name="pagination-simple" />

## Icons Only

Pair previous and next icon buttons with a rows-per-page selector for compact table toolbars.

<ComponentPreview name="pagination-icons-only" />

## Stateful Pagination

When you want automatic page range calculation, sibling ellipsis collapsing, and controlled or uncontrolled page state, use `PaginationRoot`. When `children` and `render_children` are omitted, `PaginationRoot` renders the complete bar automatically; pass `render_children: Callback<PaginationSnapshot, Element>` to customize the layout with `PaginationPage`, `PaginationPrevButton`, and `PaginationNextButton`.

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::PaginationRoot;

#[component]
pub fn StatefulExample() -> Element {
    let mut page = use_signal(|| 1usize);

    rsx! {
        PaginationRoot {
            count: 100,
            per_page: 10,
            sibling_count: 1,
            page: Some(page()),
            on_page_change: move |next| page.set(next),
        }
    }
}
```

<ComponentPreview name="pagination-stateful" />

## Dioxus Router

By default `PaginationLink` renders an `<a>` element. Pass a `child` callback to compose it with a Dioxus Router `Link` while keeping button styling, `aria-current="page"`, and `.cn-pagination-link` hooks intact:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{PaginationItem, PaginationLink};

#[component]
pub fn RouterPageItem(page: usize, is_active: bool) -> Element {
    rsx! {
        PaginationItem {
            PaginationLink {
                is_active,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Link { to: "/items?page={page}", ..attrs, "{page}" }
                    }
                }),
            }
        }
    }
}
```

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl). Pass localized `text` props on `PaginationPrevious` and `PaginationNext`; chevron icons automatically flip in RTL layouts.

<ComponentPreview name="pagination-rtl" direction="rtl" />

## Accessibility

`Pagination` renders a `<nav role="navigation" aria-label="pagination">` landmark. Active links set `aria-current="page"`, previous/next controls include descriptive `"aria-label"` attributes, and `PaginationEllipsis` hides its visual dots with `aria-hidden="true"` while exposing `"More pages"` to screen readers.

## API Reference

### Static Pagination

| Component | Key Props |
| --- | --- |
| `Pagination` | `class` |
| `PaginationContent` | `class` |
| `PaginationItem` | `class` |
| `PaginationLink` | `is_active` (`false`), `size` (`ButtonSize::Icon`), `href`, `on_click`, `child`, `class` |
| `PaginationPrevious` | `text` (`"Previous"`), `is_active`, `href`, `on_click`, `class`, `children` |
| `PaginationNext` | `text` (`"Next"`), `is_active`, `href`, `on_click`, `class`, `children` |
| `PaginationEllipsis` | `class` |

### Stateful Pagination

| Component | Key Props |
| --- | --- |
| `PaginationRoot` | `count`, `per_page` (`1`), `sibling_count` (`1`), `page`, `default_page` (`1`), `on_page_change`, `loop_focus`, `dir`, `render_children`, `class` |
| `PaginationPage` | `page: PageData`, `size`, `disabled`, `aria_label`, `on_click`, `child`, `class` |
| `PaginationPrevButton` | `text` (`"Previous"`), `disabled`, `on_click`, `child`, `class`, `children` |
| `PaginationNextButton` | `text` (`"Next"`), `disabled`, `on_click`, `child`, `class`, `children` |
