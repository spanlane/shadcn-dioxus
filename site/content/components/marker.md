---
title: Marker
description: Displays a compact visual marker with optional icon and content slots.
section: Components
order: 70
---

<ComponentPreview name="marker-demo" description="Marker variants with icon and content slots." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add marker
```

### Or copy the component source

<ComponentSource name="marker" title="src/components/ui/marker.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Marker { variant: MarkerVariant::Default,
            MarkerIcon { "•" }
            MarkerContent { "Active" }
        }
    }
}
```

## Accessibility

`Marker` emits `data-slot="marker"`, supports `MarkerVariant`, polymorphic rendering via `child`, and `marker_variants(variant, class)` for custom elements. Mark decorative icons with `aria-hidden="true"` when `MarkerContent` already conveys the status text.
