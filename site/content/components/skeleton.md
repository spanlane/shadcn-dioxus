---
title: Skeleton
description: Use to show a placeholder while content is loading.
section: Components
order: 90
---

<ComponentPreview name="skeleton-demo" description="Pulsing Skeleton placeholders for avatar and text lines." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add skeleton
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="skeleton" title="src/components/ui/skeleton.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::Skeleton;

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex items-center space-x-4",
            Skeleton { class: "size-12 rounded-full" }
            div { class: "space-y-2",
                Skeleton { class: "h-4 w-[250px]" }
                Skeleton { class: "h-4 w-[200px]" }
            }
        }
    }
}
```

## Accessibility

`Skeleton` renders a decorative `<div data-slot="skeleton">` with `animate-pulse`. Pair loading regions with `aria-busy="true"` on the enclosing container so assistive technologies announce that content is loading.
