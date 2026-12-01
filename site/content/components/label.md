---
title: Label
description: Renders an accessible label associated with form controls.
section: Components
order: 65
---

<ComponentPreview name="label-demo" description="Label paired with a form Input control." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add label
```

### Or copy the component source

<ComponentSource name="label" title="src/components/ui/label.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Input, Label};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "grid gap-2",
            Label { r#for: "email", "Email address" }
            Input { id: "email", r#type: "email", placeholder: "you@example.com" }
        }
    }
}
```

## Accessibility

`Label` wraps `monoxus::Label` and emits `data-slot="label"`. Associate it with a form control via `r#for` (or place it inside a `Field`) so clicking the label focuses the control and screen readers announce the label text.
