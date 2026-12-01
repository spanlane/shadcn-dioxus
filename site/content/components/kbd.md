---
title: Kbd
description: Displays keyboard shortcuts and keycap combinations.
section: Components
order: 60
---

<ComponentPreview name="kbd-demo" description="Single Kbd keycaps and grouped KbdGroup shortcut combinations." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add kbd
```

### Or copy the component source

<ComponentSource name="kbd" title="src/components/ui/kbd.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Kbd, KbdGroup};

#[component]
pub fn Example() -> Element {
    rsx! {
        KbdGroup {
            Kbd { "⌘" }
            Kbd { "K" }
        }
    }
}
```

## Accessibility

`Kbd` renders a native `<kbd>` element with `data-slot="kbd"`, and `KbdGroup` wraps multiple keycaps in a `<kbd data-slot="kbd-group">` container for semantic keyboard input representation.
