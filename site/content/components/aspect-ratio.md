---
title: Aspect Ratio
description: Displays content within a desired ratio.
section: Components
order: 15
---

<ComponentPreview name="aspect-ratio-demo" description="AspectRatio container preserving a 16:9 frame across viewports." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="aspect-ratio" title="src/components/ui/aspect_ratio.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::AspectRatio;

#[component]
pub fn Example() -> Element {
    rsx! {
        AspectRatio { ratio: 16.0 / 9.0, class: "bg-muted rounded-lg",
            div { class: "flex size-full items-center justify-center", "16:9" }
        }
    }
}
```

## Accessibility

`AspectRatio` wraps `monoxus::AspectRatio` and emits `data-slot="aspect-ratio"`. Provide descriptive `alt` text on images or `aria-label` on non-text media placed inside the container.
