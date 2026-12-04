---
title: Collapsible
description: An interactive component which expands and collapses a panel.
section: Components
order: 145
---

<ComponentPreview name="collapsible-demo" description="Interactive Collapsible section with toggleable trigger and revealed content." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add collapsible
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="collapsible" title="src/components/ui/collapsible.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Collapsible, CollapsibleContent, CollapsibleTrigger};

#[component]
pub fn Example() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        Collapsible {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            CollapsibleTrigger { "Toggle details" }
            CollapsibleContent { "Hidden content revealed when expanded." }
        }
    }
}
```

## Accessibility

`Collapsible`, `CollapsibleTrigger`, and `CollapsibleContent` wrap `monoxus::collapsible` primitives, automatically linking `aria-expanded` and `aria-controls` between the trigger and content panel. Both controlled (`open` + `on_open_change`) and uncontrolled (`default_open`) modes are supported, along with polymorphic `child` rendering.
