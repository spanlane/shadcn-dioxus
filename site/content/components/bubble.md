---
title: Bubble
description: Displays chat or message bubbles with alignment, variants, and reactions.
section: Components
order: 30
---

<ComponentPreview name="bubble-demo" description="Grouped Bubble messages with start/end alignment, variants, and reactions." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add bubble
```

### Or copy the component source

<ComponentSource name="bubble" title="src/components/ui/bubble.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactions, BubbleReactionsSide,
    BubbleVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        BubbleGroup {
            Bubble { variant: BubbleVariant::Default, align: BubbleAlign::Start,
                BubbleContent { "Hello from shadcn-dioxus." }
                BubbleReactions { side: BubbleReactionsSide::Bottom, "👍 2" }
            }
        }
    }
}
```

## Accessibility

`Bubble` supports seven visual variants (`Default`, `Secondary`, `Muted`, `Tinted`, `Outline`, `Ghost`, `Destructive`), `BubbleAlign` (`Start`, `End`), polymorphic `BubbleContent` via `child`, and `BubbleReactions` with `interactive: bool` for clickable reaction controls.
