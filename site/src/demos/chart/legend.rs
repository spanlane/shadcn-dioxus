use dioxus::prelude::*;
use shadcn_dioxus::{
    BarChart, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendAlign,
    ChartLegendContent, ChartTooltip, ChartTooltipContent,
};

#[component]
pub fn ChartLegendDemo() -> Element {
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
        ChartDatum::new("Apr")
            .with_value("desktop", 73.0)
            .with_value("mobile", 190.0),
        ChartDatum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0),
        ChartDatum::new("Jun")
            .with_value("desktop", 214.0)
            .with_value("mobile", 140.0),
    ];

    rsx! {
        ChartContainer {
            id: "tutorial-legend",
            config: config,
            data: data.clone(),
            class: "min-h-[240px] w-full max-w-lg",
            BarChart {
                data: data,
                show_grid: true,
                show_x_axis: true,
                show_y_axis: true,
            }
            ChartTooltip {
                ChartTooltipContent {}
            }
            ChartLegend {
                align: ChartLegendAlign::Bottom,
                ChartLegendContent {
                    align: ChartLegendAlign::Bottom,
                }
            }
        }
    }
}
