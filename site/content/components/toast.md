---
title: Toast
description: Composable toast primitives and an isolated imperative toast manager.
section: Components
order: 260
links:
  doc: monoxus:toast
  api: monoxus:toast#api-reference
---

<ComponentPreview
  name="toast-demo"
  description="Base UI Toast using the module-level toast() manager to dispatch notifications with an Undo action."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

<Steps className="mb-0 pt-2">

<Step>Run the following command:</Step>

```bash
shadcn-dioxus add toast
```

<Step>Mount `ToastToaster` near the root of your application.</Step>

```rust title="src/main.rs" showLineNumbers {2,8}
use dioxus::prelude::*;
use shadcn_dioxus::ToastToaster;

#[component]
fn App() -> Element {
    rsx! {
        ToastToaster {
            // Your application routes and content
        }
    }
}
```

</Steps>

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the peer `button` component if you have not already:</Step>

```bash
shadcn-dioxus add button
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="toast" title="src/components/ui/toast.rs" />

<Step>Update the import paths to match your project setup and mount `ToastToaster` at the root of your app.</Step>

</Steps>

</TabsContent>

</CodeTabs>

<Callout variant="note" icon="info" title="Isolated Store">
`Toast` uses its own isolated module-level `toast()` manager (`create_toast_manager()`) by default, so `ToastToaster` and `Sonner`'s `<Toaster />` can coexist on the same page without cross-firing notifications into each other's viewports.
</Callout>

## Usage

Mount `ToastToaster` near the root of your application, then call `shadcn_dioxus::toast::toast()` anywhere—or call `use_toast_manager()` from any descendant component rendered inside `ToastToaster` / `ToastProvider`:

```rust showLineNumbers
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ToastOptions};
```

```rust showLineNumbers
rsx! {
    Button {
        on_click: move |_| {
            let _ = toast().success(
                "Saved changes",
                Some(ToastOptions {
                    description: Some("Your workspace settings are up to date.".to_string()),
                    ..Default::default()
                }),
            );
        },
        "Add Toast"
    }
}
```

## Composition

Use `ToastToaster` for a pre-wired setup, or compose the individual primitives directly for custom layouts:

```text
ToastProvider
└── ToastPortal
    └── ToastViewport
        └── ToastPositioner (optional floating anchor wrapper)
            └── Toast
                ├── ToastArrow (optional anchor arrow inside ToastPositioner)
                └── ToastContent
                    ├── ToastTitle
                    ├── ToastDescription
                    ├── ToastAction
                    └── ToastClose
```

## Types

Dispatch semantic notification variants (`Default`, `Success`, `Info`, `Warning`, and high-priority `Error` with `ToastPriority::High`).

<ComponentPreview name="toast-types" />

## Action

Pass a `ToastActionData` with `.with_handler(...)` in `ToastOptions` to render an interactive action button.

```rust showLineNumbers
use std::cell::Cell;
use std::rc::Rc;

use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{ToastActionData, ToastId, ToastOptions};

let id_cell: Rc<Cell<Option<ToastId>>> = Rc::new(Cell::new(None));
let id_for_close = id_cell.clone();
let id = toast().add(
    "Event created",
    Some(ToastOptions {
        action: Some(
            ToastActionData::new("Undo", "Undo event creation").with_handler(move || {
                if let Some(tid) = id_for_close.get() {
                    toast().close(Some(tid));
                }
            }),
        ),
        ..Default::default()
    }),
);
id_cell.set(Some(id));
```

## Promise

Track an async future across `Loading`, `Success`, and `Error` states with `toast().promise_options(...)`.

<ComponentPreview name="toast-promise" />
