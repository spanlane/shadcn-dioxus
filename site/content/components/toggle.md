---
title: Toggle
description: A two-state button that can be either on or off.
section: Components
order: 110
---

<ComponentPreview name="toggle-demo" description="Interactive Toggle button with default and outline variants across sizes." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add toggle
```

### Or copy the component source

<ComponentSource name="toggle" title="src/components/ui/toggle.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Toggle, ToggleSize, ToggleVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Toggle {
            variant: ToggleVariant::Outline,
            size: ToggleSize::Default,
            "Bold"
        }
    }
}
```

## Accessibility

`Toggle` wraps `monoxus::Toggle`, manages `aria-pressed` and `data-state="on" | "off"`, and supports `ToggleVariant` (`Default`, `Outline`), `ToggleSize` (`Default`, `Sm`, `Lg`), and `toggle_variants(variant, size, class)`. Provide an `aria-label` when rendering an icon-only toggle.
