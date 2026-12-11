---
title: Slider
description: An input where the user selects a value or range from within a given minimum and maximum.
section: Components
order: 180
---

<ComponentPreview
  name="slider-demo"
  description="Range slider selecting a single value within a bounded interval."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add slider
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="slider" title="src/components/ui/slider.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Slider, SliderValue};

#[component]
pub fn Example() -> Element {
    rsx! {
        Slider {
            default_value: Some(SliderValue::Single(33.0)),
            max: 100.0,
            step: 1.0,
        }
    }
}
```

## Range

Pass `SliderValue::Multiple` with two values for a range slider.

<ComponentPreview name="slider-range" />

## Multiple Thumbs

Pass `SliderValue::Multiple` with three or more values to render multiple thumbs.

<ComponentPreview name="slider-multiple" />

## Vertical

Set `orientation: SliderOrientation::Vertical` for vertical sliders.

<ComponentPreview name="slider-vertical" />

## Controlled

Bind `value` and `on_value_change` to track slider updates in reactive state.

<ComponentPreview name="slider-controlled" />

## Disabled

Pass `disabled: true` to disable pointer and keyboard interaction.

<ComponentPreview name="slider-disabled" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="slider-rtl" direction="rtl" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Slider` | `value`, `default_value`, `on_value_change`, `on_value_commit` | Controlled or uncontrolled slider value using `SliderValue::Single(f64)` or `SliderValue::Multiple(Vec<f64>)`. |
| `Slider` | `min`, `max`, `step`, `steps`, `min_steps_between_thumbs`, `order_policy` | Value bounds, stepping granularity, and multi-thumb ordering constraints. |
| `Slider` | `orientation`, `dir`, `inverted`, `disabled`, `required`, `invalid` | Orientation (`Horizontal` / `Vertical`), text direction (`Direction`), and form validation states. |

## Accessibility

`Slider` renders each thumb with `role="slider"`, `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and `aria-orientation`. Users can adjust values with `Arrow` keys, `PageUp`, `PageDown`, `Home`, and `End`, and the fill direction adapts automatically when `dir` is set to `Direction::Rtl`.
