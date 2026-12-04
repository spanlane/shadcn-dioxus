---
title: Badge
description: Displays a badge or a component that looks like a badge.
section: Components
order: 20
---

<ComponentPreview name="badge-demo" description="Badge variants including default, secondary, destructive, outline, ghost, and link." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="badge" title="src/components/ui/badge.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant};

#[component]
pub fn Example() -> Element {
    rsx! {
        Badge { variant: BadgeVariant::Secondary, "Beta" }
    }
}
```

## Accessibility

`Badge` renders a `<span>` by default and supports polymorphic rendering via `child` (for example, rendering an `<a>` link with `BadgeVariant::Link`). For Blitz Native compatibility where `:has()` selectors are not evaluated, pass `icon_start: true` or `icon_end: true` when placing leading or trailing icons inside a badge.
