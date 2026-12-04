---
title: Carousel
description: A carousel with motion and keyboard navigation built on headless primitives.
section: Components
order: 345
---

<ComponentPreview name="carousel-demo" description="Horizontal carousel with previous/next controls and keyboard navigation." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="carousel" title="src/components/ui/carousel.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext,
    CarouselPrevious,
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

## Accessibility

`Carousel` wraps `monoxus::carousel` primitives with `role="region"` and `aria-roledescription="carousel"`, while each `CarouselItem` exposes `role="group"`, `aria-roledescription="slide"`, and `aria-label="N of M"`. `CarouselPrevious` and `CarouselNext` automatically reflect disabled state at track boundaries (unless `loop_slides` is enabled) and pair with keyboard arrow navigation and the reactive `use_carousel` / `CarouselApi` handle across Web and Blitz Native.
