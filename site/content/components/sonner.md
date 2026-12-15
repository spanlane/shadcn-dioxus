---
title: Sonner
description: An opinionated toast component for Dioxus.
section: Components
order: 255
links:
  doc: monoxus:toast
  api: monoxus:toast#api-reference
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
use shadcn_dioxus::sonner::{ToastOptions, ToastUpdate, toast};
use shadcn_dioxus::{Button, ButtonVariant, ToastType};
```

```rust showLineNumbers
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
