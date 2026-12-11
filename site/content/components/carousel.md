---
title: Carousel
description: A carousel with motion and keyboard navigation built on headless primitives.
section: Components
order: 345
---

<ComponentPreview name="carousel-demo" previewClassName="h-80 sm:h-[32rem]" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add carousel
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Add the `Button` component to your project.</Step>

`CarouselPrevious` and `CarouselNext` compose `Button`. Make sure `button` is installed in your project.

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="carousel" title="src/components/ui/carousel.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Carousel { class: "w-full max-w-xs",
            CarouselContent {
                for index in 1..=5 {
                    CarouselItem { key: "{index}",
                        div { class: "p-1",
                            Card {
                                CardContent { class: "flex aspect-square items-center justify-center p-6",
                                    span { class: "text-4xl font-semibold", "{index}" }
                                }
                            }
                        }
                    }
                }
            }
            CarouselPrevious {}
            CarouselNext {}
        }
    }
}
```

## Composition

Use the following composition to build a `Carousel`:

```text
Carousel
├── CarouselContent
│   ├── CarouselItem
│   └── CarouselItem
├── CarouselPrevious
└── CarouselNext
```

## Sizes

Use Tailwind `basis-*` utilities on `CarouselItem` to display multiple slides per viewport.

<ComponentPreview name="carousel-size" />

```rust showLineNumbers {3-5}
Carousel {
    CarouselContent {
        CarouselItem { class: "basis-1/3", "..." }
        CarouselItem { class: "basis-1/3", "..." }
        CarouselItem { class: "basis-1/3", "..." }
    }
}
```

## Spacing

Adjust inter-slide spacing by pairing `ps-*` on `CarouselItem` with a matching negative `-ms-*` margin on `CarouselContent`.

<ComponentPreview name="carousel-spacing" />

```rust showLineNumbers /-ms-2/ /ps-2/
Carousel {
    CarouselContent { class: "-ms-2 md:-ms-4",
        CarouselItem { class: "ps-2 md:ps-4", "..." }
        CarouselItem { class: "ps-2 md:ps-4", "..." }
    }
}
```

## Orientation

Set `orientation: Some(CarouselOrientation::Vertical)` to stack slides vertically.

<ComponentPreview name="carousel-orientation" previewClassName="h-[32rem]" />

## Options

Pass a `CarouselOptions` struct via `opts` to configure alignment, looping, drag behavior, or autoplay.

```rust showLineNumbers {2-6}
Carousel {
    opts: Some(
        CarouselOptions::new()
            .with_align(CarouselAlign::Start)
            .with_loop(true),
    ),
    CarouselContent {
        CarouselItem { "..." }
        CarouselItem { "..." }
    }
}
```

## API

Use `set_api` and `on_select` to read slide counts, observe the active slide index, or trigger programmatic navigation via `CarouselApi`.

<ComponentPreview name="carousel-api" previewClassName="sm:h-[32rem]" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl). Pass matching `dir` and `CarouselOptions::new().with_direction(dir)` values so track movement and keyboard arrow keys mirror naturally.

<ComponentPreview name="carousel-rtl" direction="rtl" previewClassName="h-80 sm:h-[32rem]" />

## API Reference

### Carousel

| Prop | Type | Default |
| --- | --- | --- |
| `opts` | `Option<CarouselOptions>` | `None` |
| `orientation` | `Option<CarouselOrientation>` (`Horizontal`, `Vertical`) | `Horizontal` |
| `dir` | `Option<Direction>` | `None` |
| `loop_slides` | `Option<bool>` | `None` |
| `disabled` | `Option<bool>` | `None` |
| `set_api` | `Option<EventHandler<CarouselApi>>` | `None` |
| `on_select` | `Option<EventHandler<usize>>` | `None` |
| `class` | `Option<String>` | `None` |

### CarouselPrevious & CarouselNext

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `ButtonVariant` | `ButtonVariant::Outline` |
| `size` | `ButtonSize` | `ButtonSize::IconSm` |
| `disabled` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

## Accessibility

- Renders `role="region"` and `aria-roledescription="carousel"` on `Carousel`, and `role="group"` with `aria-roledescription="slide"` and `aria-label="N of M"` on each `CarouselItem`.
- Supports keyboard arrow navigation and automatically disables boundary navigation buttons unless looping is enabled.
- `CarouselPrevious` and `CarouselNext` include screen-reader labels (`Previous slide` and `Next slide`).
