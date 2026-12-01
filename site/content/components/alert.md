---
title: Alert
description: Displays a callout for user attention.
section: Components
order: 10
---

<ComponentPreview name="alert-demo" description="Default and destructive Alert callouts with title, description, and optional action." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add alert
```

### Or copy the component source

<ComponentSource name="alert" title="src/components/ui/alert.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Alert, AlertAction, AlertDescription, AlertTitle, AlertVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Alert { variant: AlertVariant::Default, has_action: true,
            AlertTitle { "Heads up!" }
            AlertDescription { "You can add components to your app using the CLI." }
            AlertAction { "Dismiss" }
        }
    }
}
```

## Accessibility

`Alert` renders with `role="alert"` so assistive technologies announce status updates immediately. For Blitz Native compatibility where CSS `:has()` selectors are not evaluated, pass `has_icon: true` or `has_action: true` on `Alert` when rendering leading icons or an `AlertAction` slot.
