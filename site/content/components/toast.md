---
title: Toast
description: Composable Base UI-style toast primitives and imperative toast manager backed by monoxus.
section: Components
order: 260
---

<ComponentPreview name="toast-demo" description="Composable ToastToaster using use_toast_manager() to dispatch and dismiss notifications." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add toast
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toast" title="src/components/ui/toast.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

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
