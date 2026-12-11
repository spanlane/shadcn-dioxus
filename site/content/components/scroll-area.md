---
title: Scroll Area
description: Augments native scroll functionality for custom, cross-browser styling.
section: Components
order: 240
---

<ComponentPreview name="scroll-area-demo" previewClassName="h-96" description="Scroll Area with custom styled vertical scrollbar over a list of tags." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add scroll-area
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="scroll-area" title="src/components/ui/scroll_area.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::ScrollArea;

#[component]
pub fn Example() -> Element {
    rsx! {
        ScrollArea { class: "h-[200px] w-[350px] rounded-md border p-4",
            "Your scrollable content here."
        }
    }
}
```

## Composition

`ScrollArea` automatically renders the viewport, matching `ScrollBar` tracks for the selected `orientation`, and corner spacer:

```text
ScrollArea (orientation: Vertical | Horizontal | Both)
├── Viewport (your children)
└── ScrollBar (auto-mounted per orientation)
```

Use `ScrollAreaOrientation::Horizontal` or `ScrollAreaOrientation::Both` on `ScrollArea` rather than nesting `<ScrollBar />` inside `ScrollArea` children. `ScrollBar` is also exported if you compose directly with `ScrollAreaRoot`.

## Horizontal

Set `orientation: ScrollAreaOrientation::Horizontal` on `ScrollArea` to enable a horizontal scrollbar track.

<ComponentPreview name="scroll-area-horizontal" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="scroll-area-rtl" direction="rtl" previewClassName="h-auto" />

## API Reference

### ScrollArea

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `orientation` | `ScrollAreaOrientation` | `Vertical` | Controls which `ScrollBar` tracks are mounted (`Vertical`, `Horizontal`, or `Both`). |
| `r#type` | `ScrollAreaType` | `Hover` | Scrollbar visibility behavior (`Auto`, `Always`, `Scroll`, or `Hover`). |
| `scroll_hide_delay` | `u64` | `600` | Delay in milliseconds before hiding scrollbars after scrolling stops. |
| `dir` | `Option<ScrollAreaDirection>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`), placing the vertical scrollbar on the inline-end edge. |
| `scrollbar_x_class` | `Option<String>` | `None` | Additional CSS classes forwarded to the horizontal `ScrollBar`. |
| `scrollbar_y_class` | `Option<String>` | `None` | Additional CSS classes forwarded to the vertical `ScrollBar`. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the outer scroll container. |

### ScrollBar

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `orientation` | `ScrollAreaOrientation` | `Vertical` | Axis of the custom scrollbar track (`Vertical` or `Horizontal`). |
| `force_mount` | `bool` | `false` | Keeps the scrollbar mounted regardless of overflow or visibility mode. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the scrollbar track. |

## Accessibility

- Preserves native keyboard scrolling (`ArrowUp`, `ArrowDown`, `ArrowLeft`, `ArrowRight`, `PageUp`, `PageDown`, `Home`, and `End`) as well as mouse wheel and touch momentum.
- Keeps the scrollable viewport keyboard-focusable with a visible focus ring so keyboard users can scroll overflow regions directly.
- Set `orientation: ScrollAreaOrientation::Horizontal` or `ScrollAreaOrientation::Both` on `ScrollArea` when horizontal overflow is expected.
