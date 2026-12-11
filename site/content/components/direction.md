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

```rust showLineNumbers /dir: "rtl"/ /Direction::Rtl/
use dioxus::prelude::*;
use shadcn_dioxus::{Direction, DirectionProvider};

#[component]
pub fn App() -> Element {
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

## API Reference

| Symbol | Signature / Props | Description |
|---|---|---|
| `DirectionProvider` | `dir: Option<Direction>`, `direction: Option<Direction>`, `children: Element` | Provides reading direction context to descendants (`direction` takes precedence over `dir`; defaults to `Direction::Ltr`). |
| `use_direction` | `fn use_direction(override_dir: Option<Direction>) -> Direction` | Returns `override_dir` if provided, otherwise reads the nearest `DirectionProvider` context (falling back to `Direction::Ltr`). |
| `Direction` | `Direction::Ltr`, `Direction::Rtl` | Enum representing left-to-right and right-to-left reading directions. |

## Accessibility

Pairing HTML `dir="rtl"` with `DirectionProvider` ensures screen readers, bidirectional text layout, CSS logical spacing, floating overlay alignment, and keyboard arrow navigation (such as tabs, sliders, calendars, and menus) all stay consistent across languages.
