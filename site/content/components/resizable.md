---
title: Resizable
description: Accessible resizable panel groups and layouts with keyboard and pointer support.
section: Components
order: 340
---

<ComponentPreview name="resizable-demo" description="Horizontal and vertical resizable panel groups with draggable and keyboard-accessible handles." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add resizable
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="resizable" title="src/components/ui/resizable.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        ResizablePanelGroup {
            orientation: ResizableOrientation::Horizontal,
            class: "max-w-md rounded-lg border",
            ResizablePanel { default_size: 50.0,
                div { class: "flex h-[200px] items-center justify-center p-6",
                    span { class: "font-semibold", "One" }
                }
            }
            ResizableHandle { with_handle: true }
            ResizablePanel { default_size: 50.0,
                div { class: "flex h-[200px] items-center justify-center p-6",
                    span { class: "font-semibold", "Two" }
                }
            }
        }
    }
}
```

## Accessibility

`ResizablePanelGroup`, `ResizablePanel`, and `ResizableHandle` wrap `monoxus::resizable` primitives following the WAI-ARIA Window Splitter pattern. `ResizableHandle` exposes `role="separator"`, perpendicular `aria-orientation`, `aria-valuenow` / `aria-valuemin` / `aria-valuemax`, and `aria-controls`, supporting pointer dragging as well as `Arrow`, `Shift+Arrow`, `Home`, `End`, `Enter` (collapse/expand), and `Escape` (cancel drag) keyboard interactions across Web and Blitz Native.
