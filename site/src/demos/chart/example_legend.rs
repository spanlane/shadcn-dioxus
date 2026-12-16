use dioxus::prelude::*;
use shadcn_dioxus::{AxisCategoryFormat, BarChart, Chart};

fn monthly_data() -> Vec<Chart::Datum> {
    vec![
        Chart::Datum::new("January")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        Chart::Datum::new("February")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        Chart::Datum::new("March")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
        Chart::Datum::new("April")
            .with_value("desktop", 73.0)
            .with_value("mobile", 190.0),
        Chart::Datum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0),
        Chart::Datum::new("June")
            .with_value("desktop", 214.0)
            .with_value("mobile", 140.0),
    ]
}

#[component]
pub fn ChartExampleLegend() -> Element {
    let config = Chart::Config::new()
        .with_series("desktop", "Desktop", "#2563eb")
        .with_series("mobile", "Mobile", "#60a5fa");
    let data = monthly_data();

    rsx! {
        Chart::Container {
            config: config,
            data: data.clone(),
            class: "min-h-[200px] w-full",
            BarChart {
                data: data,
                show_grid: true,
                show_x_axis: true,
                show_y_axis: false,
                x_category_format: AxisCategoryFormat::Truncate(3),
            }
            Chart::Tooltip {
                Chart::TooltipContent {}
            }
            Chart::Legend {
                Chart::LegendContent {}
            }
        }
    }
}
