---
title: Radio Group
description: A set of checkable buttons where no more than one button can be checked at a time.
section: Components
order: 175
---

<ComponentPreview name="radio-group-demo" description="Interactive RadioGroup with multiple options and associated labels." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add radio-group
```

### Or copy the component source

<ComponentSource name="radio-group" title="src/components/ui/radio_group.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Label, RadioGroup, RadioGroupItem};

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| "comfortable".to_string());

    rsx! {
        RadioGroup {
            value: Some(selected()),
            on_value_change: move |next| selected.set(next),
            div { class: "flex items-center gap-2",
                RadioGroupItem { id: "r1", value: "default" }
                Label { r#for: "r1", "Default" }
            }
            div { class: "flex items-center gap-2",
                RadioGroupItem { id: "r2", value: "comfortable" }
                Label { r#for: "r2", "Comfortable" }
            }
        }
    }
}
```

## Accessibility

`RadioGroup` and `RadioGroupItem` wrap `monoxus::radio_group` primitives with `role="radiogroup"`, `role="radio"`, `aria-checked`, and roving arrow-key navigation (`ArrowUp`, `ArrowDown`, `ArrowLeft`, `ArrowRight`). `RadioGroupItem` reads radio-group context and pushes `aria-invalid="true"` when the group is invalid so invalid borders and rings render consistently in both Web and Blitz Native.
