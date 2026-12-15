---
title: Separator
description: Visually or semantically separates content.
section: Components
order: 85
links:
  doc: monoxus:separator
  api: monoxus:separator#api-reference
---

<ComponentPreview name="separator-demo" description="Horizontal and vertical Separator dividers." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add separator
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="separator" title="src/components/ui/separator.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::Separator;
```

```rust showLineNumbers
rsx! {
    div { class: "flex flex-col gap-4",
        div { "Section A" }
        Separator {}
        div { "Section B" }
    }
}
```

## Vertical

Use `orientation: SeparatorOrientation::Vertical` for a vertical divider between inline items.

<ComponentPreview name="separator-vertical" />

## Menu

Vertical separators between menu items with descriptions.

<ComponentPreview name="separator-menu" />

## List

Horizontal separators between list rows.

<ComponentPreview name="separator-list" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="separator-rtl" direction="rtl" />
