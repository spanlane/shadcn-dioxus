---
title: Breadcrumb
description: Displays the path to the current resource using a hierarchy of links.
section: Components
order: 25
---

<ComponentPreview name="breadcrumb-demo" description="Hierarchical Breadcrumb trail with links, ellipsis, separator, and current page." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add breadcrumb
```

### Or copy the component source

<ComponentSource name="breadcrumb" title="src/components/ui/breadcrumb.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbPage, BreadcrumbSeparator,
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
                    BreadcrumbEllipsis {}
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

## Accessibility

`Breadcrumb` renders a `<nav aria-label="breadcrumb">` landmark, `BreadcrumbPage` sets `aria-current="page"` and `aria-disabled="true"`, and `BreadcrumbSeparator` and `BreadcrumbEllipsis` are marked `aria-hidden="true"` (with an `sr-only` `"More"` label on the ellipsis).
