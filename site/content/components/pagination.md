---
title: Pagination
description: Pagination with page navigation, next and previous links.
section: Components
order: 290
---

<ComponentPreview name="pagination-demo" description="Pagination navigation bar with previous/next controls, active page state, and ellipsis." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add pagination
```

### Or copy the component source

<ComponentSource name="pagination" title="src/components/ui/pagination.rs" />

</Steps>

## Usage

```rust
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

## Accessibility

`Pagination` renders a semantic `<nav role="navigation" aria-label="pagination">` landmark with `aria-current="page"` on active links and screen-reader labels on `PaginationEllipsis`. For stateful page computation, `PaginationRoot`, `PaginationPage`, `PaginationPrevButton`, and `PaginationNextButton` wrap `monoxus::pagination` with `data-selected=""` presence attributes for consistent dual-host styling across Web and Blitz Native.
