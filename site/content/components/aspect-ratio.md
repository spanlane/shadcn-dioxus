---
title: Aspect Ratio
description: Displays content within a desired ratio.
section: Components
order: 15
---

<ComponentPreview
  name="aspect-ratio-demo"
  description="AspectRatio container framing an image at a 16:9 ratio."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add aspect-ratio
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="aspect-ratio" title="src/components/ui/aspect_ratio.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::AspectRatio;

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "w-full max-w-sm",
            AspectRatio { ratio: 16.0 / 9.0, class: "rounded-lg bg-muted",
                img {
                    src: "/images/landscape.jpg",
                    alt: "Landscape photo",
                    class: "size-full rounded-lg object-cover",
                }
            }
        }
    }
}
```

## Square

A square aspect ratio container using `ratio: 1.0`. Useful for thumbnails, album covers, and gallery tiles.

<ComponentPreview name="aspect-ratio-square" />

## Portrait

A portrait aspect ratio container using `ratio: 9.0 / 16.0`. Useful for vertical media and stories.

<ComponentPreview name="aspect-ratio-portrait" previewClassName="h-96" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="aspect-ratio-rtl"
  direction="rtl"
  previewClassName="h-96"
/>

## API Reference

### AspectRatio

Displays content constrained to a desired width-to-height ratio.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `ratio` | `f64` | `1.0` | Desired width divided by height (for example `16.0 / 9.0` or `9.0 / 16.0`). |
| `class` | `Option<String>` | `None` | Additional classes merged onto the container. |
| `style` | `Option<String>` | `None` | Optional inline CSS styles. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for a custom wrapper element. |

## Accessibility

`AspectRatio` is a purely presentational layout container. Provide meaningful `alt` text on `<img>` elements or an `aria-label` on non-text media rendered inside it, and pair captioned figures with semantic `<figure>` and `<figcaption>` elements.
