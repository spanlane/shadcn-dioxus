---
title: Chart
description: Pure-Rust SVG charts with responsive containers, CSS-variable theming, tooltips, and legends for Web and Blitz Native.
section: Components
order: 360
---

<ComponentPreview name="chart-demo" description="Interactive pure-Rust SVG charts with theme-aware series colors, tooltips, and legends." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="chart" title="src/components/ui/chart.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::ui::chart::{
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
        ChartContainer { config: config, class: "min-h-[240px] w-full",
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

## Primitives

All six chart primitives are implemented in pure Rust with SVG geometry and zero JavaScript dependencies, distributed under the `MIT OR Apache-2.0` license:

- `BarChart` — Grouped or stacked vertical bar charts with computed tick scales (`compute_nice_ticks`, `compute_bar_rects`).
- `LineChart` — Linear or smooth polyline series (`build_polyline_path`).
- `AreaChart` — Filled area series with optional stacking (`build_area_path`).
- `PieChart` — Pie and donut charts with configurable inner radius (`compute_pie_slices`, `build_arc_path`).
- `RadarChart` — Multi-axis polygon grids and series overlays (`build_radar_grid_polygon_points`, `build_radar_polygon_points`).
- `RadialChart` — Concentric radial arc gauges (`compute_radial_bars`, `build_radial_arc_stroke_path`).

## Theming & Blitz Native Architecture

`ChartContainer` and `ChartStyle` map each series key in `ChartConfig` to a CSS custom property (`--color-{key}`) with automatic fallbacks to the semantic theme tokens `--chart-1` through `--chart-5`. Both `ChartColor::Static` and light/dark `ChartColor::Theme(ChartThemeColors)` pairs are supported.

Every SVG primitive applies `style="color: var(--color-{key}, var(--chart-{n}))"` alongside `fill="currentColor"` or `stroke="currentColor"`. This pattern ensures that both browser SVG engines and Blitz `usvg` resolve CSS custom properties and `.dark` theme overrides consistently without runtime JavaScript or canvas shims.

## Tooltips & Legends

- `ChartTooltip` and `ChartTooltipContent` read the active datum from `ChartContext` (`use_chart` / `try_use_chart`) and support `ChartTooltipIndicator::Dot`, `Line`, and `Dashed`.
- `ChartLegend` and `ChartLegendContent` render deterministic series swatches from `ChartConfig` with `ChartLegendAlign` positioning.

## Accessibility

Interactive hit targets are rendered as percentage-aligned transparent HTML `<button type="button">` overlays positioned over each datum. This enables hover, click, and keyboard `Tab` focus tooltip interactions uniformly across Web and Blitz Native.
