---
title: Separator
description: Visually or semantically separates content.
section: Components
order: 85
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
use dioxus::prelude::*;
use shadcn_dioxus::Separator;

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { "Section A" }
            Separator {}
            div { "Section B" }
        }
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

## API Reference

### Separator

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `orientation` | `SeparatorOrientation` | `Horizontal` | Divider axis (`Horizontal` or `Vertical`). |
| `decorative` | `bool` | `true` | When `true`, emits `role="none"`; when `false`, exposes `role="separator"` and `aria-orientation`. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Custom root renderer receiving merged ARIA and data attributes. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the divider element. |

## Accessibility

- Defaults to `decorative: true` (`role="none"`) so purely visual dividers are ignored by assistive technologies.
- Pass `decorative: false` when the divider marks a meaningful content boundary so screen readers announce `role="separator"` with its `aria-orientation`.
