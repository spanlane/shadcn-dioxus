---
title: Sonner
description: An opinionated toast component for Dioxus.
section: Components
order: 255
---

<ComponentPreview
  name="sonner-demo"
  description="Sonner toast notification with description and interactive undo action."
/>

## About

Sonner is inspired by [emilkowalski/sonner](https://sonner.emilkowal.ski) and built as a drop-in notification toaster with stacked animations, status icons, rich colors, async promise tracking, and multi-position viewports.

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
shadcn-dioxus add sonner
```

<Step>Mount the `Toaster` component once at the root of your application:</Step>

```rust showLineNumbers title="src/main.rs" {2,10}
use dioxus::prelude::*;
use shadcn_dioxus::Toaster;

#[component]
fn App() -> Element {
    rsx! {
        main {
            // Your routes and pages
        }
        Toaster {}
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

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="sonner" title="src/components/ui/sonner.rs" />

<Step>Mount the `Toaster` component once at the root of your application:</Step>

```rust showLineNumbers title="src/main.rs" {2,10}
use dioxus::prelude::*;
use shadcn_dioxus::Toaster;

#[component]
fn App() -> Element {
    rsx! {
        main {
            // Your routes and pages
        }
        Toaster {}
    }
}
```

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Import the imperative `toast` API from `shadcn_dioxus::sonner::toast` and dispatch notifications from any event handler:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastOptions, ToastUpdate, toast};
use shadcn_dioxus::{Button, ButtonVariant, ToastType};

#[component]
pub fn Example() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let id = toast::loading("Saving changes...", None);
                let _ = toast::update(
                    id,
                    ToastUpdate::new()
                        .with_type(ToastType::Success)
                        .with_title("Event has been created")
                        .with_description("Sunday, December 03, 2026 at 9:00 AM"),
                );
            },
            "Show Toast"
        }
    }
}
```

## Types

Dispatch default, success, info, warning, error, or async `toast::promise` notifications:

<ComponentPreview name="sonner-types" />

## Description

Pass `description` in `ToastOptions` to display supporting text beneath the title:

<ComponentPreview name="sonner-description" />

## Position

Override the viewport corner per toast using `ToastOptions::position`, or set a default `position` prop on `Toaster`:

<ComponentPreview name="sonner-position" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="sonner-rtl" direction="rtl" />

## API Reference

| Symbol | Key Props / Methods | Description |
|---|---|---|
| `Toaster` | `position`, `theme`, `rich_colors`, `expand`, `visible_toasts`, `close_button`, `duration`, `gap`, `dir`, `icons`, `toaster_id` | Root notification host rendering portaled per-position viewports. Mount once at the application root. |
| `sonner::toast` | `message`, `success`, `info`, `warning`, `error`, `loading`, `promise`, `promise_with_options`, `update`, `dismiss`, `set_position`, `for_toaster` | Imperative notification dispatch, in-place updates, and promise lifecycle helpers. |
| `ToastOptions` | `description`, `duration`, `action`, `cancel`, `position`, `dismissible`, `close_button`, `toaster_id` | Per-toast overrides passed to `sonner::toast::*` calls. |
| `ToastUpdate` | `with_type`, `with_title`, `with_description`, `with_duration` | Structured in-place patch payload for `toast::update(id, patch)`. |
| `ToastPosition` | `TopLeft`, `TopCenter`, `TopRight`, `BottomLeft`, `BottomCenter`, `BottomRight` | Screen corner or edge placement for `Toaster` and per-toast overrides. |

## Accessibility

`Toaster` renders notifications in an accessible landmark region (`role="region"`) with polite status announcements for informational toasts and assertive `role="alert"` announcements for warnings and errors. Auto-dismiss timers pause on hover, focus, or tab visibility change, and keyboard users can press `Escape` to dismiss the active toast or swipe to dismiss on touch devices.
