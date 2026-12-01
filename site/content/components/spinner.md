---
title: Spinner
description: Displays a loading indicator for pending operations.
section: Components
order: 95
---

<ComponentPreview name="spinner-demo" description="Animated Spinner indicator with status semantics." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add spinner
```

### Or copy the component source

<ComponentSource name="spinner" title="src/components/ui/spinner.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::Spinner;

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            Spinner {}
            span { "Loading..." }
        }
    }
}
```

## Accessibility

`Spinner` renders with `role="status"` and `aria-label="Loading"` by default, and overrides `aria-hidden` on its inner `Loader2` icon so screen readers can announce the loading state.
