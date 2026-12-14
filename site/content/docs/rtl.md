---
title: RTL
description: Right-to-left layout and directionality support for shadcn-dioxus components.
section: Get Started
order: 45
---

`shadcn-dioxus` components support right-to-left (RTL) layouts out of the box. Spacing, borders, alignment, popovers, and keyboard navigation adapt automatically for Arabic, Hebrew, Persian, and other RTL scripts across Web and Blitz Native.

<ComponentPreview
  name="card-demo"
  direction="rtl"
  previewClassName="h-auto"
  hideCode
  caption="A component preview rendered in RTL mode."
  className="mb-8"
/>

## Quick Start

<Steps>

### Wrap your root layout with `DirectionProvider`

Set both the HTML `dir="rtl"` attribute (so CSS logical properties and `rtl:*` utilities activate) and `DirectionProvider { dir: Some(Direction::Rtl) }` (so headless primitives mirror keyboard arrow navigation and floating placement).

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
                // Your application routes and UI
            }
        }
    }
}
```

### Enable RTL in `components.json`

When installing Copy-Own components with the CLI, set `"rtl": true` in `components.json` so any physical directional utilities are automatically transformed to logical equivalents.

```json title="components.json" /"rtl": true/
{
  "$schema": "https://shadcn-dioxus-site.gocoder7.workers.dev/schema/components.json",
  "style": "nova",
  "rtl": true,
  "tailwind": {
    "css": "assets/input.css",
    "baseColor": "neutral",
    "cssVariables": true
  },
  "aliases": {
    "components": "crate::components",
    "ui": "crate::components::ui",
    "utils": "crate::lib::utils"
  }
}
```

</Steps>

## Reading the Active Direction

Use `use_direction` inside any descendant of `DirectionProvider` to adapt custom layouts or imperative behavior:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Direction, use_direction};

#[component]
pub fn DirectionalLabel() -> Element {
    let dir = use_direction(None);
    let label = match dir {
        Direction::Ltr => "Left-to-right",
        Direction::Rtl => "Right-to-left",
    };
    rsx! { span { "{label}" } }
}
```

## Logical Utilities and Icon Mirroring

`shadcn-dioxus` registry styles use Tailwind CSS v4 logical utilities (`ps-*`, `pe-*`, `ms-*`, `me-*`, `start-*`, `end-*`, `border-s`, `rounded-s-*`, `text-start`) and `rtl:*` variants so components work identically in LTR and RTL without duplicating stylesheets.

For directional icons such as arrows and chevrons, add the `cn-rtl-flip` utility class so the glyph mirrors automatically inside `[dir="rtl"]` subtrees and resets inside nested `[dir="ltr"]` islands:

```rust /cn-rtl-flip/
use dioxus::prelude::*;
use shadcn_dioxus::icons::ArrowRight;

#[component]
pub fn NextIcon() -> Element {
    rsx! {
        ArrowRight { class: "cn-rtl-flip size-4" }
    }
}
```

## Portal Overlays and Mixed-Direction Subtrees

Overlays rendered through portals (`Dialog`, `Drawer`, `DropdownMenu`, `Popover`, `Select`, `Sheet`, `Tooltip`) read reading direction from `DirectionProvider`. When embedding an RTL island inside an otherwise LTR page (such as the documentation previews on this site), wrap the island in both `dir: "rtl"` and `DirectionProvider { dir: Some(Direction::Rtl) }`, or pass `dir: Some(Direction::Rtl)` directly to components that expose a `dir` prop.

<Callout variant="note" title="Interactive RTL Showcase">
Explore a multi-component Arabic RTL layout with breadcrumbs, tabs, progress bars, switches, and pagination in the [RTL example](/examples/rtl) or see the [Direction component](/docs/components/direction) reference.
</Callout>
