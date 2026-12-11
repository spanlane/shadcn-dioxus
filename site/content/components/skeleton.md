---
title: Skeleton
description: Use to show a placeholder while content is loading.
section: Components
order: 90
---

<ComponentPreview
  name="skeleton-demo"
  description="Pulsing Skeleton placeholders for avatar and text lines."
/>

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

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="skeleton" title="src/components/ui/skeleton.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::Skeleton;

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            Skeleton { class: "size-12 rounded-full" }
            div { class: "space-y-2",
                Skeleton { class: "h-4 w-[250px]" }
                Skeleton { class: "h-4 w-[200px]" }
            }
        }
    }
}
```

## Avatar

<ComponentPreview name="skeleton-avatar" />

## Card

<ComponentPreview name="skeleton-card" previewClassName="h-80" />

## Text

<ComponentPreview name="skeleton-text" />

## Form

<ComponentPreview name="skeleton-form" />

## Table

<ComponentPreview name="skeleton-table" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="skeleton-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Skeleton` | `class`, `attributes`, `children` | Pulsing placeholder surface (`animate-pulse`) accepting sizing and shape utility classes (`h-*`, `w-*`, `size-*`, `rounded-full`). |

## Accessibility

`Skeleton` renders a decorative pulsing placeholder `<div>`. Mark loading regions with `aria-busy="true"` on the enclosing container so assistive technologies announce that content is loading.
