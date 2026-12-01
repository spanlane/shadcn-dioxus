---
title: Typography
description: Styles for headings, paragraphs, lists, blockquotes, and inline code using Tailwind CSS v4 utilities.
section: Components
order: 115
---

<ComponentPreview name="typography-demo" description="Typography scale rendered with Tailwind CSS v4 utility classes." />

## Overview

Typography is a documentation-only Tailwind CSS v4 styling guide rather than a standalone registry component. Apply the utility classes directly to semantic HTML elements in your RSX views.

## Usage

```rust
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        article { class: "space-y-4",
            h1 { class: "scroll-m-20 text-4xl font-extrabold tracking-tight text-balance",
                "Taxing Laughter: The Joke Tax Chronicles"
            }
            p { class: "leading-7 [&:not(:first-child)]:mt-6",
                "Once upon a time, in a far-off land, there was a very lazy king."
            }
            blockquote { class: "mt-6 border-l-2 pl-6 italic",
                "After all, everyone enjoys a good joke."
            }
            code { class: "bg-muted relative rounded px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold",
                "shadcn-dioxus"
            }
        }
    }
}
```

## Accessibility

Use semantic heading levels (`h1` through `h4`) in logical order without skipping levels so screen reader outlines remain navigable across Web and Blitz Native.
