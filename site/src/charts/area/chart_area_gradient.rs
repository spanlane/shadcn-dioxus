use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{AreaChart, AxisCategoryFormat, Card, Chart, CurveKind, Padding};

const RAW_DATA: &[(&str, f64, f64)] = &[
    ("January", 186.0, 80.0),
    ("February", 305.0, 200.0),
    ("March", 237.0, 120.0),
    ("April", 73.0, 190.0),
    ("May", 209.0, 130.0),
    ("June", 214.0, 140.0),
];

#[component]
pub fn ChartAreaGradient() -> Element {
    let config = Chart::Config::new()
        .with_series("mobile", "Mobile", "var(--chart-2)")
        .with_series("desktop", "Desktop", "var(--chart-1)");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .map(|(month, desktop, mobile)| {
            Chart::Datum::new(*month)
                .with_value("mobile", *mobile)
                .with_value("desktop", *desktop)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Area Chart - Gradient" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content {
                Chart::Container {
                    id: "area-gradient",
                    config: config,
                    data: data.clone(),
                    AreaChart {
                        data: data,
                        series: vec!["mobile".to_owned(), "desktop".to_owned()],
                        stacked: true,
                        padding: Some(Padding::new(0.0, 12.0, 30.0, 12.0)),
                        curve: Some(CurveKind::Natural),
                        gradient: true,
                        gradient_fill_opacity: Some(0.4),
                        top_opacity: Some(0.8),
                        bottom_opacity: Some(0.1),
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        x_category_format: AxisCategoryFormat::Truncate(3),
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {}
                    }
                }
            }
            Card::Footer {
                div { class: "flex w-full items-start gap-2 text-sm",
                    div { class: "grid gap-2",
                        div { class: "flex items-center gap-2 leading-none font-medium",
                            "Trending up by 5.2% this month "
                            TrendingUp { class: "h-4 w-4" }
                        }
                        div { class: "flex items-center gap-2 leading-none text-muted-foreground",
                            "January - June 2024"
                        }
                    }
                }
            }
        }
    }
}
