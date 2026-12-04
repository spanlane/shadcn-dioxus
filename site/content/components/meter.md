---
title: Meter
description: A graphical display of a numeric value that varies within a defined range.
section: Components
order: 300
---

<ComponentPreview name="meter-demo" description="Interactive scalar meter displaying a bounded numeric value with a clamped fill indicator." />

> **Note:** `Meter` is a Monoxus-native registry extension (`shadcn-dioxus add meter`) styled with Tailwind v4 semantic tokens so it adapts across all registry styles.

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add meter
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="meter" title="src/components/ui/meter.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Meter, MeterIndicator};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            // Renders a default styled MeterIndicator automatically
            Meter { min: 0.0, value: 72.0, max: 100.0 }

            // Or provide a custom MeterIndicator
            Meter { min: 0.0, value: 85.0, max: 100.0,
                MeterIndicator { class: "bg-destructive" }
            }
        }
    }
}
```

## Parts & Props

- `Meter`: Wraps `monoxus::meter::MeterRoot` (`data-slot="meter"`). Accepts `min: f64` (default `0.0`), `value: f64` (default `0.0`), `max: f64` (default `100.0`), `id`, `class`, `style`, `child`, `on_mounted`, and `children`. Automatically renders a default `MeterIndicator` when `children` is omitted.
- `MeterIndicator`: Fill bar (`data-slot="meter-indicator"`) that reads the clamped `0..=100%` percentage from `Meter` context and applies an inline `translateX` transform. Accepts `id`, `class`, `style`, `child`, and `children`.

## Accessibility

`Meter` forwards raw `min`, `value`, and `max` to `monoxus::meter::MeterRoot`, exposing `role="meter"`, `aria-valuemin`, `aria-valuemax`, and `aria-valuenow`. The visual fill bar clamps out-of-range or non-finite values to `0..=100%` using an inline `translateX` transform for consistent rendering across Web and Blitz Native.
