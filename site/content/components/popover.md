---
title: Popover
description: Displays rich content in a portal, triggered by a button.
section: Components
order: 235
---

<ComponentPreview name="popover-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add popover
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="popover" title="src/components/ui/popover.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Popover, PopoverContent, PopoverDescription, PopoverHeader,
    PopoverTitle, PopoverTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Popover {
            PopoverTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Popover"
                        }
                    }
                }),
            }
            PopoverContent {
                PopoverHeader {
                    PopoverTitle { "Title" }
                    PopoverDescription { "Description text here." }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Popover`:

```text
Popover
├── PopoverTrigger
└── PopoverContent
    └── PopoverHeader
        ├── PopoverTitle
        └── PopoverDescription
```

## Basic

A simple popover with a header, title, and description.

<ComponentPreview name="popover-basic" />

## Align

Use the `align` prop on `PopoverContent` (`PopoverAlign::Start`, `Center`, or `End`) to control horizontal alignment relative to the trigger.

<ComponentPreview name="popover-align" />

## With Form

Compose [`FieldGroup`](/docs/components/field), [`Field`](/docs/components/field), and [`Input`](/docs/components/input) inside `PopoverContent` for inline settings forms.

<ComponentPreview name="popover-form" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="popover-rtl" direction="rtl" />

## Accessibility

`Popover` wires `aria-haspopup="dialog"`, `aria-expanded`, and `aria-controls` between `PopoverTrigger` and `PopoverContent`, traps or manages focus cleanly according to `modal`, and restores focus to the trigger when dismissed via `Escape` or outside pointer interaction. Pass a `child` callback on `PopoverTrigger` when composing with `Button` so trigger attributes merge onto the button without nesting interactive elements.

## API Reference

| Component | Key Props |
| --- | --- |
| `Popover` | `open`, `default_open`, `on_open_change`, `modal` |
| `PopoverTrigger` | `disabled`, `child`, `class` |
| `PopoverAnchor` | `child`, `class` |
| `PopoverContent` | `side` (`Option<PopoverSide>`), `align` (`PopoverAlign::Center`), `side_offset` (`4.0`), `align_offset`, `avoid_collisions`, `scroll_lock`, `force_mount`, `keep_mounted`, `class` |
| `PopoverHeader` / `PopoverTitle` / `PopoverDescription` | `class` |
