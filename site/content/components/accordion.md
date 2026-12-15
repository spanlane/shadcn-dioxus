---
title: Accordion
description: A vertically stacked set of interactive headings that each reveal a section of content.
section: Components
order: 120
links:
  doc: monoxus:accordion
  api: monoxus:accordion#api-reference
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
use shadcn_dioxus::{Accordion, AccordionMode};
```

```rust showLineNumbers
rsx! {
    Accordion::Root {
        mode: AccordionMode::Single { collapsible: true },
        default_value: "item-1",
        Accordion::Item { value: "item-1",
            Accordion::Trigger { "Is it accessible?" }
            Accordion::Content { "Yes. It adheres to the WAI-ARIA design pattern." }
        }
        Accordion::Item { value: "item-2",
            Accordion::Trigger { "Is it styled?" }
            Accordion::Content { "Yes. It ships with default styles that match your theme." }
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
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[450px]"
/>

## Disabled

Use the `disabled` prop on `AccordionItem` to disable individual items.

<ComponentPreview
  name="accordion-disabled"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[300px]"
/>

## Borders

Add `border` to the `Accordion` and `border-b last:border-b-0` to the `AccordionItem` to add borders to the items.

<ComponentPreview
  name="accordion-borders"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[300px]"
/>

## Card

Wrap the `Accordion` inside a [`Card`](/docs/components/card) component.

<ComponentPreview
  name="accordion-card"
  align="start"
  previewClassName="*:data-[slot=accordion]:max-w-sm h-[435px]"
/>

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="accordion-rtl"
  align="start"
  direction="rtl"
/>
