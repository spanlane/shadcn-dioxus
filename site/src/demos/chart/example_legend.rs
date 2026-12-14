use dioxus::prelude::*;
use shadcn_dioxus::{
    BarChart, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendContent,
    ChartTooltip, ChartTooltipContent,
};

fn monthly_data() -> Vec<ChartDatum> {
    vec![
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
    ]
}

#[component]
pub fn ChartExampleLegend() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "#2563eb")
        .with_series("mobile", "Mobile", "#60a5fa");
    let data = monthly_data();

    rsx! {
        ChartContainer {
            config: config,
            data: data.clone(),
            class: "min-h-[200px] w-full",
            BarChart {
                data: data,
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
    }
}
