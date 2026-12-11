---
title: Toast
description: Composable toast primitives and an isolated imperative toast manager.
section: Components
order: 260
---

<ComponentPreview
  name="toast-demo"
  description="Composable ToastToaster using use_toast_manager() to dispatch and dismiss notifications."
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
`Toast` uses its own isolated `toaster_id` store (`DEFAULT_TOAST_ID`) by default, so `ToastToaster` and `Sonner`'s `<Toaster />` can coexist on the same page without cross-firing notifications into each other's viewports.
</Callout>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Button, ToastToaster, use_toast_manager};

#[component]
pub fn Example() -> Element {
    let manager = use_toast_manager();

    rsx! {
        ToastToaster {
            Button {
                on_click: move |_| {
                    let _ = manager.success("Saved changes", None);
                },
                "Add Toast"
            }
        }
    }
}
```

## Composition

Use `ToastToaster` for a pre-wired setup, or compose the individual primitives directly for custom layouts:

```text
ToastProvider
└── ToastPortal
    └── ToastViewport
        └── Toast
            └── ToastContent
                ├── ToastTitle
                ├── ToastDescription
                ├── ToastAction
                └── ToastClose
```

## Simple

Dispatch a minimal notification with a single message string.

<ComponentPreview name="toast-simple" />

## With Title

Provide both a title and a supporting description using `ToastOptions`.

<ComponentPreview name="toast-title" />

## With Action

Attach an interactive button with `ToastActionData` and `.with_handler(...)`.

<ComponentPreview name="toast-action" />

## Destructive

Use `manager.error(...)` for failed operations and retry prompts.

<ComponentPreview name="toast-destructive" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="toast-rtl" direction="rtl" />

## API Reference

### ToastToaster

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `toaster_id` | `Option<String>` | `DEFAULT_TOAST_ID` | Store isolation identifier so multiple toast systems coexist cleanly. |
| `position` | `ToastPosition` | `BottomRight` | Default corner placement for stacked toast cards. |
| `expand` | `bool` | `false` | Whether the toast stack starts expanded by default. |
| `visible_toasts` | `usize` | `3` | Maximum simultaneously visible toasts in the stack. |
| `close_button` | `bool` | `true` | Renders a dismiss button on each dismissible toast. |
| `duration` | `Option<Duration>` | `None` | Default auto-dismiss duration for newly dispatched toasts. |
| `gap` | `f64` | `14.0` | Vertical gap in pixels between stacked toast cards. |
| `portal_disabled` | `bool` | `false` | Renders the viewport inline instead of teleporting into a portal. |

### ToastManager

Obtain a handle via `use_toast_manager()`, `create_toast_manager()`, or `ToastManager::for_toaster("custom-id")`.

| Method | Signature | Description |
| --- | --- | --- |
| `add` / `message` | `(title, Option<ToastOptions>) -> ToastId` | Dispatches a default toast notification. |
| `success` / `info` / `warning` / `error` / `loading` | `(title, Option<ToastOptions>) -> ToastId` | Dispatches a typed toast with matching status icon. |
| `update` | `(ToastId, ToastUpdate) -> bool` | Updates an existing toast in place and re-arms dismissal timers when leaving `Loading`. |
| `promise` | `async (future, loading_msg, success_fn, error_fn)` | Tracks an async future across loading, success, and error states. |
| `close` / `dismiss` | `(Option<ToastId>)` | Dismisses a single toast by ID, or all active toasts when `None`. |

## Accessibility

`ToastViewport` exposes a landmark `role="region"` for notifications with keyboard dismissal (`Escape`), pause-on-hover and pause-on-focus timers, and accessible labels on `ToastAction` (`alt_text`) and `ToastClose` (`aria_label`).
