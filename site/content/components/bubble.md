---
title: Bubble
description: Displays chat or message bubbles with alignment, variants, and reactions.
section: Components
order: 30
---

<ComponentPreview name="bubble-demo" description="Grouped Bubble messages with start/end alignment, variants, and reactions." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add bubble
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="bubble" title="src/components/ui/bubble.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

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
