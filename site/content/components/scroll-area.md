---
title: Scroll Area
description: Augments native scroll functionality for custom, cross-browser styling.
section: Components
order: 240
links:
  doc: monoxus:scroll-area
  api: monoxus:scroll-area#api-reference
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
use shadcn_dioxus::ScrollArea;
```

```rust showLineNumbers
rsx! {
    ScrollArea::Root { class: "h-[200px] w-[350px] rounded-md border p-4",
        "Your scrollable content here."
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
