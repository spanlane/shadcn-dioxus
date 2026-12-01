---
title: Aspect Ratio
description: Displays content within a desired ratio.
section: Components
order: 15
---

<ComponentPreview name="aspect-ratio-demo" description="AspectRatio container preserving a 16:9 frame across viewports." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add aspect-ratio
```

### Or copy the component source

<ComponentSource name="aspect-ratio" title="src/components/ui/aspect_ratio.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::AspectRatio;

#[component]
pub fn Example() -> Element {
    rsx! {
        AspectRatio { ratio: 16.0 / 9.0, class: "bg-muted rounded-lg",
            div { class: "flex size-full items-center justify-center", "16:9" }
        }
    }
}
```

## Accessibility

`AspectRatio` wraps `monoxus::AspectRatio` and emits `data-slot="aspect-ratio"`. Provide descriptive `alt` text on images or `aria-label` on non-text media placed inside the container.
