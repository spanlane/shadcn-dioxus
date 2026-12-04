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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="separator" title="src/components/ui/separator.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Separator, SeparatorOrientation};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { "Section A" }
            Separator { orientation: SeparatorOrientation::Horizontal }
            div { "Section B" }
        }
    }
}
```

## Accessibility

`Separator` wraps `monoxus::Separator` with `decorative: true` by default (`role="none"`). Pass `decorative: false` when the divider represents a semantic boundary so it exposes `role="separator"` and `aria-orientation`.
