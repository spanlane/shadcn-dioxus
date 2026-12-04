---
title: Sonner
description: An opinionated toast component for Dioxus.
section: Components
order: 255
---

<ComponentPreview name="sonner-demo" description="Sonner Toaster dispatching default, success, info, warning, and error notifications." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add sonner
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="sonner" title="src/components/ui/sonner.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Button, Toaster, toast};

#[component]
pub fn Example() -> Element {
    rsx! {
        Toaster { rich_colors: true }
        Button {
            onclick: move |_| {
                toast::success("Event has been created", None);
            },
            "Show Toast"
        }
    }
}
```

## Accessibility

`Toaster` wraps `monoxus::toast` primitives (`ToastProvider`, `ToastViewport`, and `ToastRoot`) with ARIA live-region announcements, swipe-to-dismiss, hover/focus timer pause, and `Escape` / hotkey (`Alt+T`) viewport focus. Entrance and exit animations use Blitz-safe CSS transitions driven by `[data-mounted="true"]` and `[data-swipe-out="true"]` (without `@starting-style` or `:has()`), and the `<ol data-sonner-toaster>` container enforces `outline: none` on `:focus` / `:focus-visible` to prevent stray focus rings on 0px-height viewports in Web and Blitz Native.
