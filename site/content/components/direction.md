---
title: Direction
description: Provides LTR or RTL text direction context for descendant components.
section: Components
order: 45
---

<ComponentPreview name="direction-demo" description="DirectionProvider switching between LTR and RTL reading direction." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add direction
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="direction" title="src/components/ui/direction.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{use_direction, Direction, DirectionProvider};

#[component]
pub fn Example() -> Element {
    rsx! {
        DirectionProvider { dir: Direction::Rtl,
            DirectionReadout {}
        }
    }
}

#[component]
fn DirectionReadout() -> Element {
    let dir = use_direction(None);
    rsx! {
        span { "{dir:?}" }
    }
}
```

## Accessibility

`DirectionProvider` wraps `monoxus::foundation::shared::use_direction_context` and accepts either `dir` or `direction` props. Call `use_direction(None)` in descendants to read the active `Direction` (`Ltr` or `Rtl`).
