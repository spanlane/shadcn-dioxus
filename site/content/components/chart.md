---
title: Chart
description: Pure-Rust SVG charts with responsive containers, CSS-variable theming, tooltips, and legends.
section: Components
order: 360
---

<ComponentPreview name="chart-demo" />

Introducing **Charts** — a pure-Rust SVG charting collection designed to compose cleanly with your existing theme tokens and UI primitives, with zero JavaScript dependencies.

[Browse the Charts Library](/charts).

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add chart
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="chart" title="src/components/ui/chart.rs" />

<Step>Add the chart color tokens to your CSS file.</Step>

```css title="assets/input.css" showLineNumbers
@layer base {
  :root {
    --chart-1: oklch(0.646 0.222 41.116);
    --chart-2: oklch(0.6 0.118 184.704);
    --chart-3: oklch(0.398 0.07 227.392);
    --chart-4: oklch(0.828 0.189 84.429);
    --chart-5: oklch(0.769 0.188 70.08);
  }

  .dark {
    --chart-1: oklch(0.488 0.243 264.376);
    --chart-2: oklch(0.696 0.17 162.48);
    --chart-3: oklch(0.769 0.188 70.08);
    --chart-4: oklch(0.627 0.265 303.9);
    --chart-5: oklch(0.645 0.246 16.439);
  }
}
```

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    BarChart, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendContent,
    ChartTooltip, ChartTooltipContent,
};

#[component]
pub fn Example() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data = vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("Mar")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
    ];

    rsx! {
        ChartContainer { config: config, data: data.clone(), class: "min-h-[240px] w-full",
            BarChart { data: data }
            ChartTooltip {
                ChartTooltipContent {}
            }
            ChartLegend {
                ChartLegendContent {}
            }
        }
    }
}
```

## Your First Chart

Follow these steps to build a bar chart progressively with grid lines, axes, interactive tooltips, and a legend.

<Steps>

<Step>Define your dataset and `ChartConfig`</Step>

Create a `Vec<ChartDatum>` for your categories and a `ChartConfig` mapping each series key to its display label and CSS color token.

<Callout variant="note">
Remember to set an explicit height, `min-h-[VALUE]`, or `aspect-*` class on `ChartContainer` so the chart canvas has a stable layout size on initial render.
</Callout>

<ComponentPreview name="chart-bar" previewClassName="h-80" />

<Step>Enable Grid and Axes</Step>

Turn on horizontal grid lines and X/Y axis ticks using `show_grid`, `show_x_axis`, and `show_y_axis` on `BarChart`.

<ComponentPreview name="chart-axis" previewClassName="h-80" />

<Step>Add a Tooltip</Step>

Mount `ChartTooltip` and `ChartTooltipContent` inside `ChartContainer`. Hover or focus any category to inspect formatted series values.

<ComponentPreview name="chart-tooltip" previewClassName="h-80" />

<Step>Add a Legend</Step>

Mount `ChartLegend` and `ChartLegendContent` to display color swatches that highlight series on hover or focus.

<ComponentPreview name="chart-legend" previewClassName="h-80" />

</Steps>

## Chart Primitives

All six chart primitives are implemented in pure Rust with SVG geometry:

- `BarChart` — Grouped or stacked vertical bars with rounded top corners and nice Y-axis tick scales.
- `LineChart` — Linear or smooth cubic Bezier series with optional vertex dots.
- `AreaChart` — Shaded multi-series area plots with grouped or stacked baselines.
- `PieChart` — Pie and donut charts with configurable inner and outer radii.
- `RadarChart` — Multi-axis polar polygon grids and series overlays.
- `RadialChart` — Concentric radial arc gauges with optional background tracks.

## Theming

`ChartContainer` maps each series key in `ChartConfig` to a scoped CSS custom property (`--color-{key}`) with automatic fallbacks to `--chart-1` through `--chart-5`. Use `.with_series(...)` for a single CSS color or `.with_theme_series(key, label, light, dark)` for distinct light and dark mode colors.

```rust showLineNumbers
let config = ChartConfig::new()
    .with_theme_series("desktop", "Desktop", "#2563eb", "#60a5fa")
    .with_series("mobile", "Mobile", "var(--chart-2)");
```

## API Reference

### ChartContainer

| Prop | Type | Default |
| --- | --- | --- |
| `config` | `ChartConfig` | Required |
| `data` | `Vec<ChartDatum>` | `vec![]` |
| `id` | `Option<String>` | Auto-generated |
| `class` | `Option<String>` | `None` |

### ChartTooltip & ChartTooltipContent

| Prop | Type | Default |
| --- | --- | --- |
| `indicator` | `ChartTooltipIndicator` (`Dot`, `Line`, `Dashed`) | `ChartTooltipIndicator::Dot` |
| `hide_label` | `bool` | `false` |
| `hide_indicator` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

### ChartLegend & ChartLegendContent

| Prop | Type | Default |
| --- | --- | --- |
| `align` | `ChartLegendAlign` (`Top`, `Bottom`) | `ChartLegendAlign::Bottom` |
| `hide_icon` | `bool` | `false` |
| `class` | `Option<String>` | `None` |

## Accessibility

- Pointer hover and scrub interactions track cursor coordinates cleanly in 1:1 CSS pixel space across the plot area.
- Each datum also mounts a pixel-positioned keyboard-accessible `<button type="button">` target so keyboard users can `Tab` through data points and trigger tooltips without a pointer device.
- Legend items support hover, focus, and click series highlighting.
