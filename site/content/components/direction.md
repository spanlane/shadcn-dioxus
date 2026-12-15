---
title: Direction
description: A provider component and hook that configure LTR or RTL text direction for your application.
section: Components
order: 45
---

The `DirectionProvider` component supplies reading direction (`Direction::Ltr` or `Direction::Rtl`) to descendant components. Pair it with the HTML `dir="rtl"` attribute to support right-to-left languages such as Arabic, Hebrew, and Persian. See the [RTL configuration guide](/docs/rtl) for full application setup and logical utility conventions.

<ComponentPreview
  name="direction-demo"
  description="Interactive English, Arabic, and Hebrew direction switcher combining HTML dir with DirectionProvider."
/>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="direction" title="src/components/ui/direction.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

Set both the HTML `dir="rtl"` attribute (so CSS logical properties and `rtl:*` variants activate) and `DirectionProvider` (so interactive primitives adapt keyboard arrow direction and overlay placement):

```rust showLineNumbers
use shadcn_dioxus::{Direction, DirectionProvider};
```

```rust showLineNumbers
rsx! {
    div {
        dir: "rtl",
        lang: "ar",
        DirectionProvider {
            dir: Some(Direction::Rtl),
            // Your application routes and components
        }
    }
}
```

## use_direction

Call `use_direction(None)` inside any descendant of `DirectionProvider` to read the active `Direction`, or pass `Some(Direction::Rtl)` to apply a local override:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Direction, use_direction};

#[component]
pub fn DirectionReadout() -> Element {
    let dir = use_direction(None);
    let label = match dir {
        Direction::Ltr => "Left-to-right (ltr)",
        Direction::Rtl => "Right-to-left (rtl)",
    };

    rsx! {
        span { "Current direction: {label}" }
    }
}
```

## RTL Configuration

For application-wide RTL setup, logical Tailwind utilities (`ps-*`, `pe-*`, `ms-*`, `me-*`, `border-s`, `text-start`), `cn-rtl-flip` icon mirroring, and `components.json` CLI transforms, read the [RTL guide](/docs/rtl).
