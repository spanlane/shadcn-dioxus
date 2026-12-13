---
title: Toast
description: Composable toast primitives and an isolated imperative toast manager.
section: Components
order: 260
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
use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ToastOptions};

#[component]
pub fn Example() -> Element {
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

## Promise

Track an async future across `Loading`, `Success`, and `Error` states with `toast().promise_options(...)`.

<ComponentPreview name="toast-promise" />

## Simple

Dispatch a minimal notification with a single message string.

<ComponentPreview name="toast-simple" />

## With Title

Provide both a title and a supporting description using `ToastOptions`.

<ComponentPreview name="toast-title" />

## With Action

Attach an interactive button with `ToastActionData` and `.with_handler(...)`.

<ComponentPreview name="toast-action" />

## Anchored

Compose `ToastPositioner` and `ToastArrow` with `ToastPositionerConfig` to anchor toasts to a specific DOM element ID, detect dynamic anchor unmounts via `data-anchor-hidden`, and reposition live with `ToastManager::update(...)`. Use a dedicated `ToastProvider` + `create_toast_manager()` instance when combining anchored and stacked toasts on the same page.

<ComponentPreview name="toast-anchored" />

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
| `toast_manager` | `Option<ToastManager>` | `Some(toast())` | External manager instance (defaults to the module-level `toast()` manager). |
| `toaster_id` | `Option<String>` | `None` | Optional explicit store isolation identifier when not supplying `toast_manager`. |
| `timeout` | `Option<Duration>` | `5000ms` | Default auto-dismiss timeout (`Duration::ZERO` disables auto-dismiss). |
| `limit` | `Option<usize>` | `3` | Maximum simultaneously visible non-limited toasts in the stack. |
| `position` | `ToastPosition` | `BottomRight` | Default corner placement for stacked toast cards. |
| `expand` | `bool` | `false` | Whether the toast stack starts expanded by default. |
| `close_button` | `bool` | `true` | Renders a dismiss button on each dismissible toast. |
| `portal_disabled` | `bool` | `false` | Renders the viewport inline instead of teleporting into a portal. |

### ToastPositioner & ToastArrow

| Component | Key Props | Description |
| --- | --- | --- |
| `ToastPositioner` | `toast_id`, `anchor`, `position_method`, `side`, `align`, `side_offset`, `align_offset`, `collision_boundary`, `collision_padding`, `arrow_padding`, `sticky`, `disable_anchor_tracking`, `collision_avoidance` | Floating anchor wrapper (`data-slot="toast-positioner"`) resolving `explicit prop > ToastOptions::positioner_props > defaults`. |
| `ToastArrow` | `id`, `class`, `style`, `child` | Decorative floating arrow (`data-slot="toast-arrow"`, `aria-hidden="true"`, `data-side`, `data-align`, `data-uncentered`) rendered inside `ToastPositioner`. |

### ToastManager

Obtain a handle via `shadcn_dioxus::toast::toast()`, `use_toast_manager()` (inside `ToastProvider`/`ToastToaster`), `create_toast_manager()`, or `ToastManager::for_toaster("custom-id")`.

| Method | Signature | Description |
| --- | --- | --- |
| `add` / `message` | `(title, Option<ToastOptions>) -> ToastId` | Dispatches a default toast notification. |
| `success` / `info` / `warning` / `error` / `loading` | `(title, Option<ToastOptions>) -> ToastId` | Dispatches a typed toast with matching status icon (`priority: ToastPriority::High` supported in `ToastOptions`). |
| `update` | `(ToastId, ToastUpdate) -> bool` | Updates an existing active toast in place (no-op on dismissing toasts). |
| `promise_options` | `async (future, loading, success_fn, error_fn)` | Tracks an async future across loading, success, and error option patches. |
| `close` / `dismiss` | `(Option<ToastId>)` | Dismisses a single toast by ID, or all active toasts when `None`. |

## Accessibility

`ToastViewport` exposes a landmark `role="region"` with `F6` focus toggle-in/toggle-back, keyboard dismissal (`Escape`), `inert` on limited background toasts (`data-limited`), pause-on-hover and pause-on-focus timers, and accessible labels on `ToastAction` (`alt_text`) and `ToastClose` (`aria_label`).
