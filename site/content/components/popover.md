---
title: Popover
description: Displays rich content in a portal, triggered by a button.
section: Components
order: 235
links:
  doc: monoxus:popover
  api: monoxus:popover#api-reference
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
use shadcn_dioxus::{Button, ButtonVariant, Popover};
```

```rust showLineNumbers
rsx! {
    Popover::Root {
        Popover::Trigger {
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
        Popover::Content {
            Popover::Header {
                Popover::Title { "Title" }
                Popover::Description { "Description text here." }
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
