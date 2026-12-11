---
title: Accordion
description: A vertically stacked set of interactive headings that each reveal a section of content.
section: Components
order: 120
---

<ComponentPreview
  name="accordion-demo"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[300px]"
  description="Single collapsible Accordion with expandable FAQ items."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add accordion
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="accordion" title="src/components/ui/accordion.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Accordion {
            mode: AccordionMode::Single { collapsible: true },
            default_value: "item-1",
            AccordionItem { value: "item-1",
                AccordionTrigger { "Is it accessible?" }
                AccordionContent { "Yes. It adheres to the WAI-ARIA design pattern." }
            }
            AccordionItem { value: "item-2",
                AccordionTrigger { "Is it styled?" }
                AccordionContent { "Yes. It ships with default styles that match your theme." }
            }
        }
    }
}
```

## Composition

Use the following composition to build an `Accordion`:

```text
Accordion
├── AccordionItem
│   ├── AccordionTrigger
│   └── AccordionContent
└── AccordionItem
    ├── AccordionTrigger
    └── AccordionContent
```

## Basic

A basic accordion that shows one item at a time. The first item is open by default.

<ComponentPreview
  name="accordion-basic"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[300px]"
/>

## Multiple

Use `mode: AccordionMode::Multiple` with `default_values` to allow multiple items to be open at the same time.

<ComponentPreview
  name="accordion-multiple"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[36rem] md:h-[30rem]"
/>

## Disabled

Use the `disabled` prop on `AccordionItem` to disable individual items.

<ComponentPreview
  name="accordion-disabled"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[300px]"
/>

## Borders

Add `rounded-lg border` to the `Accordion` and `border-b px-4 last:border-b-0` to each `AccordionItem` to frame the items with borders.

<ComponentPreview
  name="accordion-borders"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-96 md:h-80"
/>

## Card

Wrap the `Accordion` inside a [`Card`](/docs/components/card) component.

<ComponentPreview
  name="accordion-card"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[32rem] md:h-[28rem]"
/>

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="accordion-rtl"
  align="start"
  direction="rtl"
/>

## API Reference

### Accordion

The root container managing disclosure state and roving focus across items.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | `AccordionMode` | `AccordionMode::Single { collapsible: false }` | Controls single (`Single { collapsible }`) or multi-item (`Multiple`) expansion. |
| `default_value` | `Option<String>` | `None` | Initial open item value in single mode (uncontrolled). |
| `value` | `Option<String>` | `None` | Controlled open item value in single mode. |
| `default_values` | `Option<Vec<String>>` | `None` | Initial open item values in multiple mode (uncontrolled). |
| `values` | `Option<Vec<String>>` | `None` | Controlled open item values in multiple mode. |
| `on_value_change` | `Option<EventHandler<String>>` | `None` | Callback fired when the active item changes in single mode. |
| `on_values_change` | `Option<EventHandler<Vec<String>>>` | `None` | Callback fired when open items change in multiple mode. |
| `orientation` | `AccordionOrientation` | `AccordionOrientation::Vertical` | Keyboard navigation axis (`Vertical` or `Horizontal`). |
| `dir` | `Option<AccordionDirection>` | `None` | Explicit reading direction (`Ltr` or `Rtl`). |
| `loop_focus` | `bool` | `true` | Wraps arrow-key focus from the last trigger back to the first. |
| `disabled` | `bool` | `false` | Disables all items in the accordion. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the root container. |

### AccordionItem

A single collapsible section inside `Accordion`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `String` | Required | Unique identifier matching `default_value` / `values`. |
| `disabled` | `bool` | `false` | Prevents expanding or collapsing this item. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the item container. |

### AccordionTrigger

Heading and toggle button for an `AccordionItem`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `level` | `u8` | `3` | Heading level (`1`–`6`) rendered around the trigger button. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for a custom trigger element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the trigger button. |

### AccordionContent

Expandable content region linked to its `AccordionTrigger`.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `force_mount` | `bool` | `false` | Keeps the panel mounted in the DOM when collapsed. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the inner content container. |

## Accessibility

`Accordion` follows the WAI-ARIA Accordion pattern, automatically wiring `aria-expanded`, `aria-controls`, and `aria-labelledby` relationships between each heading trigger and content panel. Users can navigate between triggers with `ArrowDown`, `ArrowUp`, `Home`, and `End` (or `ArrowLeft` / `ArrowRight` in horizontal orientation) and toggle sections with `Enter` or `Space`. `AccordionTrigger` toggles its chevron indicator directly from `aria-expanded`.
