---
title: Badge
description: Displays a badge or a component that looks like a badge.
section: Components
order: 20
---

<ComponentPreview
  name="badge-demo"
  description="Badge variants including default, secondary, destructive, and outline."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add badge
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="badge" title="src/components/ui/badge.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Badge { variant: BadgeVariant::Secondary, "Badge" }
    }
}
```

## Variants

Use the `variant` prop to switch between `Default`, `Secondary`, `Destructive`, `Outline`, `Ghost`, and `Link`.

<ComponentPreview name="badge-variants" />

## With Icon

Render an icon inside a badge with `"data-icon": "inline-start"` (alongside `icon_start: true`) for a leading icon, or `"data-icon": "inline-end"` (alongside `icon_end: true`) for a trailing icon.

<ComponentPreview name="badge-icon" />

## With Spinner

Compose [`Spinner`](/docs/components/spinner) inside a badge to indicate in-progress work. Add `"data-icon": "inline-start"` or `"data-icon": "inline-end"` to adjust padding around the spinner.

<ComponentPreview name="badge-spinner" />

## Link

Use the `child` callback to render a polymorphic `<a>` element styled as a badge.

<ComponentPreview name="badge-link" />

## Custom Colors

Override the badge palette with utility classes such as `bg-blue-50 text-blue-700 dark:bg-blue-950 dark:text-blue-300`.

<ComponentPreview name="badge-colors" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="badge-rtl" direction="rtl" />

## API Reference

### Badge

Displays a compact label or polymorphic link styled as a badge.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `BadgeVariant` | `BadgeVariant::Default` | Visual treatment (`Default`, `Secondary`, `Destructive`, `Outline`, `Ghost`, `Link`). |
| `icon_start` | `bool` | `false` | Adjusts inline-start padding when a leading icon or spinner is present. |
| `icon_end` | `bool` | `false` | Adjusts inline-end padding when a trailing icon or spinner is present. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering an `<a>` or custom element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the badge. |

## Accessibility

`Badge` renders a `<span>` by default for static status labels. When a badge navigates or triggers an action, pass a real `<a>` or `<button>` via the `child` callback so it receives keyboard focus, exposes the proper interactive role, and displays the built-in focus ring. Mark decorative icons inside badges with `aria-hidden="true"`.
