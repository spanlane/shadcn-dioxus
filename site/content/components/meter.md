---
title: Meter
description: A graphical display of a numeric value that varies within a defined range.
section: Components
order: 300
---

<ComponentPreview name="meter-demo" />

<Callout variant="note" icon="info" title="Registry Extension">
`Meter` is a first-class registry component (`shadcn-dioxus add meter`) styled with semantic Tailwind v4 tokens so it adapts automatically across all registry styles and themes.
</Callout>

## Meter vs Progress

While often visually similar, `Meter` and [`Progress`](/docs/components/progress) serve distinct purposes:

- **Meter**: Displays a scalar measurement within a known range (for example, storage usage, battery level, CPU load, or API quota) where values can fluctuate up or down relative to capacity.
- **Progress**: Tracks advancement toward completion of an ongoing task (for example, file uploads, installations, or multi-step workflows).

If you are displaying task completion rather than capacity or gauge measurements, use [`Progress`](/docs/components/progress).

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="meter" title="src/components/ui/meter.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Meter, MeterIndicator};

#[component]
pub fn Example() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2",
            div { class: "flex items-center justify-between text-sm",
                span { id: "disk-label", "Disk usage" }
                span { class: "text-muted-foreground", "72%" }
            }
            Meter {
                min: 0.0,
                value: 72.0,
                max: 100.0,
                "aria-labelledby": "disk-label",
                "aria-valuetext": "72% disk space used",
                MeterIndicator {}
            }
        }
    }
}
```

When `Meter` has no children, it renders a default `MeterIndicator` automatically. Pass an explicit `MeterIndicator` child whenever you want custom fill colors or styling.

## Composition

```text
Meter
└── MeterIndicator (auto-rendered when children are omitted)
```

## With Label and Value Text

Pair a visible label linked via `"aria-labelledby"` with a human-readable `"aria-valuetext"` for non-percentage ranges such as token budgets or memory limits.

<ComponentPreview name="meter-label" />

## Thresholds

Swap the `MeterIndicator` color class dynamically as the measurement crosses warning or critical thresholds.

<ComponentPreview name="meter-thresholds" />

## Custom Colors

Customize the track height and background on `Meter` and the fill color on `MeterIndicator`.

<ComponentPreview name="meter-custom-colors" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="meter-rtl" direction="rtl" />

## Accessibility

`Meter` exposes `role="meter"` along with `aria-valuemin`, `aria-valuemax`, and `aria-valuenow` from the `min`, `max`, and `value` props.

- When a visible label is rendered, link its element `id` through `"aria-labelledby"` on `Meter`.
- When no visible label is present, provide a descriptive `"aria-label"`.
- Assistive technologies often announce `aria-valuenow` as a percentage; provide `"aria-valuetext"` (such as `"50% (6 hours) remaining"` or `"3000 / 4000 tokens"`) whenever raw numbers or percentages alone are ambiguous.

## API Reference

### Meter

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `min` | `f64` | `0.0` | Lower bound of the meter range (`aria-valuemin`). |
| `value` | `f64` | `0.0` | Current scalar value (`aria-valuenow`). |
| `max` | `f64` | `100.0` | Upper bound of the meter range (`aria-valuemax`). |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering a custom root element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the meter track. |
| `style` | `Option<String>` | `None` | Inline styles merged onto the meter track. |

### MeterIndicator

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Polymorphic render callback for rendering a custom indicator element. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the indicator fill bar. |
| `style` | `Option<String>` | `None` | Additional inline styles appended to the indicator transform. |
