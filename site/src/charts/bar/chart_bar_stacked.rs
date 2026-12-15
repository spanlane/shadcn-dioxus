use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{
    AxisCategoryFormat, BarChart, BarCornerMode, Card, Chart, ChartConfig, ChartDatum,
};

const RAW_DATA: &[(&str, f64, f64)] = &[
    ("January", 186.0, 80.0),
    ("February", 305.0, 200.0),
    ("March", 237.0, 120.0),
    ("April", 73.0, 190.0),
    ("May", 209.0, 130.0),
    ("June", 214.0, 140.0),
];

#[component]
pub fn ChartBarStacked() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(month, desktop, mobile)| {
            ChartDatum::new(*month)
                .with_value("desktop", *desktop)
                .with_value("mobile", *mobile)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Bar Chart - Stacked + Legend" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "bar-stacked",
                    config: config,
                    data: data.clone(),
                    BarChart {
                        data: data,
                        series: vec!["desktop".to_owned(), "mobile".to_owned()],
                        stacked: true,
                        bar_radius: 4.0,
                        corner_mode: BarCornerMode::StackEndpoints,
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        x_category_format: AxisCategoryFormat::Truncate(3),
                        show_cursor: true,
                    }
                    Chart::Tooltip {
                        Chart::TooltipContent { hide_label: true }
                    }
                    Chart::Legend {
                        Chart::LegendContent {}
                    }
                }
            }
            Card::Footer { class: "flex-col items-start gap-2 text-sm",
                div { class: "flex gap-2 leading-none font-medium",
                    "Trending up by 5.2% this month "
                    TrendingUp { class: "h-4 w-4" }
                }
                div { class: "leading-none text-muted-foreground",
                    "Showing total visitors for the last 6 months"
                }
            }
        }
    }
}
