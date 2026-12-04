---
title: Kbd
description: Displays keyboard shortcuts and keycap combinations.
section: Components
order: 60
---

<ComponentPreview name="kbd-demo" description="Single Kbd keycaps and grouped KbdGroup shortcut combinations." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add kbd
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="kbd" title="src/components/ui/kbd.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Kbd, KbdGroup};

#[component]
pub fn Example() -> Element {
    rsx! {
        KbdGroup {
            Kbd { "⌘" }
            Kbd { "K" }
        }
    }
}
```

## Accessibility

`Kbd` renders a native `<kbd>` element with `data-slot="kbd"`, and `KbdGroup` wraps multiple keycaps in a `<kbd data-slot="kbd-group">` container for semantic keyboard input representation.
