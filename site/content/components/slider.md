---
title: Slider
description: An input where the user selects a value or range from within a given minimum and maximum.
section: Components
order: 180
links:
  doc: monoxus:slider
  api: monoxus:slider#api-reference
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
use shadcn_dioxus::{Slider, SliderValue};
```

```rust showLineNumbers
rsx! {
    Slider {
        default_value: Some(SliderValue::Single(33.0)),
        max: 100.0,
        step: 1.0,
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
