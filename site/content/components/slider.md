---
title: Slider
description: An input where the user selects a value or range from within a given minimum and maximum.
section: Components
order: 180
---

<ComponentPreview name="slider-demo" description="Single-thumb and multi-thumb range Sliders with live value readouts." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add slider
```

### Or copy the component source

<ComponentSource name="slider" title="src/components/ui/slider.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn Example() -> Element {
    let mut value = use_signal(|| SliderValue::Single(50.0));

    rsx! {
        Slider {
            value: Some(value()),
            min: 0.0,
            max: 100.0,
            step: 1.0,
            on_value_change: move |next| value.set(next),
        }
    }
}
```

## Accessibility

`Slider` wraps `monoxus::slider::{SliderRoot, SliderTrack, SliderRange, SliderThumb}` and automatically renders one thumb for `SliderValue::Single` or multiple thumbs for `SliderValue::Multiple`. Each thumb exposes `role="slider"`, `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and `aria-orientation`, with full keyboard support (`Arrow` keys, `PageUp`, `PageDown`, `Home`, and `End`) across Web and Blitz Native.
