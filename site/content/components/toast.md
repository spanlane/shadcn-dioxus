---
title: Toast
description: Composable Base UI-style toast primitives and imperative toast manager backed by monoxus.
section: Components
order: 260
---

<ComponentPreview name="toast-demo" description="Composable ToastToaster using use_toast_manager() to dispatch and dismiss notifications." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add toast
```

### Or copy the component source

<ComponentSource name="toast" title="src/components/ui/toast.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ToastToaster, use_toast_manager};

#[component]
pub fn Example() -> Element {
    let manager = use_toast_manager();

    rsx! {
        ToastToaster {}
        Button {
            onclick: move |_| {
                manager.success("Saved changes", None);
            },
            "Add Toast"
        }
    }
}
```

## Accessibility

`ToastToaster` and its composable parts (`ToastProvider`, `ToastPortal`, `ToastViewport`, `Toast`, `ToastContent`, `ToastTitle`, `ToastDescription`, `ToastAction`, `ToastClose`) wrap `monoxus::toast` primitives with ARIA live-region semantics, keyboard dismissal, and pause-on-hover/focus timers. It shares the Blitz-safe CSS transition layer (`[data-mounted="true"]`, no `@starting-style`, and `outline: none` on the viewport `<ol>`) so notifications animate and dismiss cleanly in both Web and Blitz Native.
