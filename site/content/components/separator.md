---
title: Separator
description: Visually or semantically separates content.
section: Components
order: 85
---

<ComponentPreview name="separator-demo" description="Horizontal and vertical Separator dividers." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add separator
```

### Or copy the component source

<ComponentSource name="separator" title="src/components/ui/separator.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Separator, SeparatorOrientation};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { "Section A" }
            Separator { orientation: SeparatorOrientation::Horizontal }
            div { "Section B" }
        }
    }
}
```

## Accessibility

`Separator` wraps `monoxus::Separator` with `decorative: true` by default (`role="none"`). Pass `decorative: false` when the divider represents a semantic boundary so it exposes `role="separator"` and `aria-orientation`.
