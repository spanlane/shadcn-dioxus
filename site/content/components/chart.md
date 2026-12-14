---
title: Chart
description: Beautiful charts. Built using chartoxus. Copy and paste into your apps.
section: Components
order: 360
---

<ComponentPreview
  name="chart-demo"
  className="theme-blue [&_.preview]:h-auto [&_.preview]:p-0 [&_.preview]:lg:min-h-[404px] [&_.preview>div]:w-full [&_.preview>div]:border-none [&_.preview>div]:shadow-none"
  hideCode
/>

Introducing **Charts**. A collection of pure-Rust SVG chart components that you can copy and paste into your apps.

Charts are designed to look great out of the box. They work well with the other components and are fully customizable to fit your project.

[Browse the Charts Library](/charts).

## Component

We use [chartoxus](https://crates.io/crates/chartoxus) under the hood for pure-Rust SVG rendering across both Web (WASM) and Blitz Native hosts.

We designed the `chart` component with composition in mind. **You build your charts using `chartoxus` primitives (or high-level `BarChart`..`RadialChart` shells) and only bring in styled components, such as `ChartTooltip` and `ChartLegend`, when and where you need them**.

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    BarChart, ChartConfig, ChartContainer, ChartDatum, ChartTooltip, ChartTooltipContent,
};

#[component]
pub fn MyChart(config: ChartConfig, data: Vec<ChartDatum>) -> Element {
    rsx! {
        ChartContainer { config: config, data: data.clone(), class: "min-h-[200px] w-full",
            BarChart { data: data }
            ChartTooltip {
                ChartTooltipContent {}
            }
        }
    }
}
```

Low-level `chartoxus` primitives (`Chart`, `Svg`, `Grid`, `Axis`, `Bars`, `Area`, `Spline`, `Points`, `Rule`, `PointerOverlay`, `Highlight`, `KeyboardHitLayer`) are also re-exported directly from `shadcn_dioxus::chart` for custom SVG composition without lock-in.

**The components are yours**.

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

<Step>Install the following dependencies:</Step>

```bash
cargo add chartoxus
```

<Step>Copy and paste the following code into `src/components/ui/chart.rs`.</Step>

<ComponentSource name="chart" title="src/components/ui/chart.rs" />

<Step>Add the following colors to your CSS file.</Step>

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

## Your First Chart

Let's build your first chart. We'll build a bar chart, add a grid, axis, tooltip and legend.

<Steps>

<Step>Start by defining your data</Step>

The following data represents the number of desktop and mobile users for each month.

<Callout variant="note">
Your data can use any series keys you choose. Map each series key in `ChartDatum::with_value(key, val)` to its display label and color in `ChartConfig`.
</Callout>

```rust title="src/components/example_chart.rs" showLineNumbers
let chart_data = vec![
    ChartDatum::new("January").with_value("desktop", 186.0).with_value("mobile", 80.0),
    ChartDatum::new("February").with_value("desktop", 305.0).with_value("mobile", 200.0),
    ChartDatum::new("March").with_value("desktop", 237.0).with_value("mobile", 120.0),
    ChartDatum::new("April").with_value("desktop", 73.0).with_value("mobile", 190.0),
    ChartDatum::new("May").with_value("desktop", 209.0).with_value("mobile", 130.0),
    ChartDatum::new("June").with_value("desktop", 214.0).with_value("mobile", 140.0),
];
```

<Step>Define your chart config</Step>

The chart config holds configuration for the chart. This is where you place human-readable strings, such as labels, icons, and color tokens for theming.

```rust title="src/components/example_chart.rs" showLineNumbers
use shadcn_dioxus::ChartConfig;

let chart_config = ChartConfig::new()
    .with_series("desktop", "Desktop", "#2563eb")
    .with_series("mobile", "Mobile", "#60a5fa");
```

<Step>Build your chart</Step>

You can now build your chart using `ChartContainer` and `BarChart`.

<Callout className="mt-4 bg-amber-50 border-amber-200 dark:bg-amber-950/50 dark:border-amber-950">

**Important:** Remember to set a `min-h-[VALUE]` on the `ChartContainer` component. This is required for the chart to be responsive.

</Callout>

<ComponentPreview name="chart-example" previewClassName="h-80" />

</Steps>

### Add a Grid

Let's add a horizontal grid to the chart.

<Steps className="mb-0 pt-2">

<Step>Enable `show_grid: true` on `BarChart`.</Step>

```rust showLineNumbers {4}
ChartContainer { config: chart_config, data: chart_data.clone(), class: "min-h-[200px] w-full",
    BarChart {
        data: chart_data,
        show_grid: true,
        show_x_axis: false,
        show_y_axis: false,
    }
}
```

<ComponentPreview name="chart-example-grid" previewClassName="h-80" />

</Steps>

### Add an Axis

To add an x-axis to the chart, enable `show_x_axis: true`.

<Steps className="mb-0 pt-2">

<Step>Enable `show_x_axis: true` with 3-character month labels.</Step>

```rust showLineNumbers {5}
ChartContainer { config: chart_config, data: chart_data.clone(), class: "min-h-[200px] w-full",
    BarChart {
        data: chart_data,
        show_grid: true,
        show_x_axis: true,
        show_y_axis: false,
    }
}
```

<ComponentPreview name="chart-example-axis" previewClassName="h-80" />

</Steps>

### Add Tooltip

To add a tooltip, mount `ChartTooltip` and `ChartTooltipContent` inside `ChartContainer`.

<Steps className="mb-0 pt-2">

<Step>Import `ChartTooltip` and `ChartTooltipContent`.</Step>

```rust
use shadcn_dioxus::{ChartTooltip, ChartTooltipContent};
```

<Step>Add the tooltip components to your chart.</Step>

```rust showLineNumbers {9-11}
ChartContainer { config: chart_config, data: chart_data.clone(), class: "min-h-[200px] w-full",
    BarChart {
        data: chart_data,
        show_grid: true,
        show_x_axis: true,
        show_y_axis: false,
    }
    ChartTooltip {
        ChartTooltipContent {}
    }
}
```

<ComponentPreview name="chart-example-tooltip" previewClassName="h-80" />

Hover or focus any category to see the tooltip.

</Steps>

### Add Legend

We'll do the same for the legend using `ChartLegend` and `ChartLegendContent`.

<Steps className="mb-0 pt-2">

<Step>Import `ChartLegend` and `ChartLegendContent`.</Step>

```rust
use shadcn_dioxus::{ChartLegend, ChartLegendContent};
```

<Step>Add the legend components to your chart.</Step>

```rust showLineNumbers {12-14}
ChartContainer { config: chart_config, data: chart_data.clone(), class: "min-h-[200px] w-full",
    BarChart {
        data: chart_data,
        show_grid: true,
        show_x_axis: true,
        show_y_axis: false,
    }
    ChartTooltip {
        ChartTooltipContent {}
    }
    ChartLegend {
        ChartLegendContent {}
    }
}
```

<ComponentPreview name="chart-example-legend" previewClassName="h-80" />

</Steps>

Done. You've built your first chart! What's next?

- [Themes and Colors](/docs/components/chart#theming)
- [Tooltip](/docs/components/chart#tooltip)
- [Legend](/docs/components/chart#legend)

## Chart Config

The chart config is where you define the labels, icons, and colors for a chart. It is intentionally decoupled from chart data so you can share config and color tokens between charts.

```rust showLineNumbers
use shadcn_dioxus::ChartConfig;

let chart_config = ChartConfig::new()
    // Single CSS color (hex, hsl, oklch, or var(--chart-*))
    .with_series("desktop", "Desktop", "#2563eb")
    // Or distinct light and dark theme colors
    .with_theme_series("mobile", "Mobile", "#2563eb", "#dc2626");
```

## Theming

Charts have built-in support for theming. You can use CSS variables (recommended) or color values in any color format, such as hex, hsl, or oklch.

### CSS Variables

<Steps className="mb-0 pt-2">

<Step>Define your colors in your CSS file.</Step>

```css title="assets/input.css" showLineNumbers
@layer base {
  :root {
    --chart-1: oklch(0.646 0.222 41.116);
    --chart-2: oklch(0.6 0.118 184.704);
  }

  .dark {
    --chart-1: oklch(0.488 0.243 264.376);
    --chart-2: oklch(0.696 0.17 162.48);
  }
}
```

<Step>Add the color to your `ChartConfig`.</Step>

```rust title="src/components/example_chart.rs" showLineNumbers
let chart_config = ChartConfig::new()
    .with_series("desktop", "Desktop", "var(--chart-1)")
    .with_series("mobile", "Mobile", "var(--chart-2)");
```

</Steps>

### hex, hsl or oklch

You can also define your colors directly in `ChartConfig` in any CSS color format.

```rust title="src/components/example_chart.rs" showLineNumbers
let chart_config = ChartConfig::new()
    .with_series("desktop", "Desktop", "#2563eb")
    .with_series("mobile", "Mobile", "hsl(220, 98%, 61%)")
    .with_series("tablet", "Tablet", "oklch(0.5 0.2 240)")
    .with_series("laptop", "Laptop", "var(--chart-2)");
```

### Using Colors

`ChartContainer` emits scoped CSS custom properties in the format `--color-{KEY}` for every series in `ChartConfig`. Reference them anywhere inside the container with `var(--color-KEY)` or Tailwind arbitrary values such as `fill-(--color-desktop)`.

## Tooltip

A chart tooltip contains a label, name, indicator and value. You can use a combination of these to customize your tooltip.

<ComponentPreview name="chart-tooltip" hideCode previewClassName="h-72" />

You can turn on/off any of these using the `hide_label` and `hide_indicator` props and customize the indicator style using the `indicator` prop. Use `label_key` and `name_key` to select a custom config key for the tooltip label and series name.

```rust title="src/components/example_chart.rs"
use shadcn_dioxus::{ChartTooltip, ChartTooltipContent};

ChartTooltip {
    ChartTooltipContent {}
}
```

### Props

Use the following props on `ChartTooltipContent` to customize the tooltip.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `indicator` | `ChartTooltipIndicator` (`Dot`, `Line`, `Dashed`) | `Dot` | The indicator style for the tooltip. |
| `hide_label` | `bool` | `false` | Whether to hide the header label. |
| `hide_indicator` | `bool` | `false` | Whether to hide the color indicator swatch. |
| `label` | `Option<String>` | `None` | Explicit header label override. |
| `label_key` | `Option<String>` | `None` | Config key to resolve the tooltip header label. |
| `name_key` | `Option<String>` | `None` | Config key to resolve the series row label. |
| `color` | `Option<String>` | `None` | Explicit CSS color override for indicators. |
| `label_formatter` | `Option<Callback<(String, ChartDatum), String>>` | `None` | Custom formatter for the tooltip header label. |
| `formatter` | `Option<Callback<(String, f64, ChartDatum), String>>` | `None` | Custom formatter for series values. |
| `icon_renderer` | `Option<Callback<String, Element>>` | `None` | Custom icon renderer replacing the indicator swatch. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the tooltip card. |
| `label_class` | `Option<String>` | `None` | Additional classes merged onto the header label. |

### Colors

Colors are automatically referenced from `ChartConfig` via `var(--color-{key})`.

### Custom

Use `label_key` and `name_key` to map tooltip labels and series names to custom `ChartConfig` entries:

```rust showLineNumbers
let chart_config = ChartConfig::new()
    .with_series("visitors", "Total Visitors", "var(--chart-1)")
    .with_series("chrome", "Chrome", "var(--chart-1)")
    .with_series("safari", "Safari", "var(--chart-2)");

ChartTooltip {
    ChartTooltipContent {
        label_key: "visitors",
        name_key: "chrome",
    }
}
```

## Legend

Use `ChartLegend` and `ChartLegendContent` to add an interactive legend to your chart.

```rust title="src/components/example_chart.rs"
use shadcn_dioxus::{ChartLegend, ChartLegendContent};

ChartLegend {
    ChartLegendContent {}
}
```

### Colors

Colors are automatically referenced from `ChartConfig`.

### Custom

Use `align` (`ChartLegendAlign::Top` / `ChartLegendAlign::Bottom`), `hide_icon`, `name_key`, or `icon_renderer` on `ChartLegend` / `ChartLegendContent` to customize legend rendering.

## Accessibility

- Pointer hover and scrub interactions track cursor coordinates cleanly in 1:1 CSS pixel space across the plot area.
- Each datum mounts a keyboard-accessible `<button type="button">` hit target (`KeyboardHitLayer`) so keyboard users can `Tab` through data points and inspect tooltips without a pointer device.
- Pressing `Escape` dismisses active and pinned chart states.
- Legend items support hover, focus, and click-to-pin series highlighting.

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl). Pass `reversed: true` on `BarChart` when rendering in an RTL direction so categories flow right-to-left.

<ComponentPreview name="chart-rtl" direction="rtl" previewClassName="h-92" />
