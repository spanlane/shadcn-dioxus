---
title: Resizable
description: Accessible resizable panel groups and layouts with keyboard and pointer support.
section: Components
order: 340
---

<ComponentPreview name="resizable-demo" previewClassName="h-80" description="Horizontal and vertical resizable panel groups with draggable and keyboard-accessible handles." />

## About

The `Resizable` component provides accessible split-pane layouts with pointer dragging, keyboard stepping, collapsible panels, and optional layout persistence.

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="resizable" title="src/components/ui/resizable.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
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
            ResizableHandle {}
            ResizablePanel { default_size: 50.0,
                div { class: "flex h-[200px] items-center justify-center p-6",
                    span { class: "font-semibold", "Two" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `ResizablePanelGroup`:

```text
ResizablePanelGroup
├── ResizablePanel
├── ResizableHandle
└── ResizablePanel
```

## Vertical

Use `orientation: ResizableOrientation::Vertical` for vertical split layouts.

<ComponentPreview name="resizable-vertical" />

## Handle

Pass `with_handle: true` on `ResizableHandle` to display a visible drag grip indicator.

<ComponentPreview name="resizable-handle" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="resizable-rtl" direction="rtl" />

## API Reference

### ResizablePanelGroup

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `orientation` | `ResizableOrientation` | `Horizontal` | Layout axis (`Horizontal` or `Vertical`). |
| `direction` | `Option<ResizableDirection>` | Inherited | Overrides reading and drag direction (`Ltr` or `Rtl`). |
| `layout` | `Option<Vec<f64>>` | `None` | Controlled panel percentage sizes. |
| `default_layout` | `Option<Vec<f64>>` | `None` | Initial uncontrolled panel percentage sizes. |
| `on_layout_change` | `Option<EventHandler<Vec<f64>>>` | `None` | Called continuously as panels resize. |
| `on_layout_commit` | `Option<EventHandler<Vec<f64>>>` | `None` | Called when a drag or keyboard resize commits. |
| `auto_save_id` | `Option<String>` | `None` | Persistence key used with `storage`. |
| `step` / `large_step` | `f64` | `1.0` / `10.0` | Keyboard resize step size for `Arrow` and `Shift+Arrow`. |
| `disabled` | `bool` | `false` | Disables all splitter handles in the group. |
| `class` | `Option<String>` | `None` | Additional CSS classes (supports explicit sizing such as `h-[200px]`). |

### ResizablePanel

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `default_size` | `OptionalResizableSize` | `None` | Initial panel size (`f64` percentage or `ResizableSize`). |
| `min_size` / `max_size` | `ResizableSize` | `0%` / `100%` | Lower and upper size constraints. |
| `collapsible` | `bool` | `false` | Allows collapsing the panel via drag or `Enter`. |
| `collapsed_size` | `ResizableSize` | `0%` | Size applied when collapsed. |
| `on_resize` | `Option<EventHandler<f64>>` | `None` | Called with the updated panel percentage. |
| `on_collapse` / `on_expand` | `Option<EventHandler<()>>` | `None` | Lifecycle callbacks when collapsing or expanding. |

### ResizableHandle

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `with_handle` | `bool` | `false` | Renders a visible grip handle indicator centered on the 1px divider. |
| `disabled` | `bool` | `false` | Disables pointer and keyboard resizing on this handle. |
| `on_dragging` | `Option<EventHandler<bool>>` | `None` | Fired when a drag gesture starts or ends. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the splitter handle. |

## Accessibility

- Follows the WAI-ARIA Window Splitter pattern: each `ResizableHandle` exposes `role="separator"`, perpendicular `aria-orientation`, `aria-valuenow`, `aria-valuemin`, `aria-valuemax`, and `aria-controls`.
- Supports pointer dragging as well as keyboard resizing with `Arrow` keys, `Shift+Arrow` for larger steps, `Home`/`End` for bounds, `Enter` to toggle collapsible panels, and `Escape` to cancel an active drag.
