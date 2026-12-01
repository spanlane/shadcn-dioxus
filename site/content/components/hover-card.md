---
title: Hover Card
description: For sighted users to preview content available behind a link.
section: Components
order: 220
---

<ComponentPreview name="hover-card-demo" description="Hover Card previewing profile details when hovering over a trigger." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add hover-card
```

### Or copy the component source

<ComponentSource name="hover-card" title="src/components/ui/hover_card.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{HoverCard, HoverCardContent, HoverCardTrigger};

#[component]
pub fn Example() -> Element {
    rsx! {
        HoverCard {
            HoverCardTrigger { "@dioxus" }
            HoverCardContent {
                div { class: "space-y-1",
                    h4 { class: "text-sm font-semibold", "@dioxus" }
                    p { class: "text-sm text-muted-foreground",
                        "Fullstack Rust framework for web, desktop, and mobile."
                    }
                }
            }
        }
    }
}
```

## Accessibility

`HoverCard` wraps `monoxus::hover_card` primitives with configurable open/close delays and pointer-safe hover transitions. Because hover cards are intended as supplementary visual previews for sighted users, keep essential actions accessible directly from the trigger or destination page. `HoverCardContent` preserves `FloatingContentChildProps` (default `align = Center`, `side_offset = 4.0`) for accurate floating geometry in both Web and Blitz Native.
