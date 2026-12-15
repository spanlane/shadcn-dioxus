---
title: Resizable
description: Accessible resizable panel groups and layouts with keyboard and pointer support.
section: Components
order: 340
links:
  doc: monoxus:resizable
  api: monoxus:resizable#api-reference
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
use shadcn_dioxus::{Resizable, ResizableOrientation};
```

```rust showLineNumbers
rsx! {
    Resizable::PanelGroup {
        orientation: ResizableOrientation::Horizontal,
        class: "max-w-md rounded-lg border",
        Resizable::Panel { default_size: 50.0,
            div { class: "flex h-[200px] items-center justify-center p-6",
                span { class: "font-semibold", "One" }
            }
        }
        Resizable::Handle {}
        Resizable::Panel { default_size: 50.0,
            div { class: "flex h-[200px] items-center justify-center p-6",
                span { class: "font-semibold", "Two" }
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
