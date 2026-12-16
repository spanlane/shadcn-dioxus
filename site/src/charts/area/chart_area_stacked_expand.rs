use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{AreaChart, AxisCategoryFormat, Card, Chart, CurveKind, Padding, StackMode};

const RAW_DATA: &[(&str, f64, f64, f64)] = &[
    ("January", 186.0, 80.0, 45.0),
    ("February", 305.0, 200.0, 100.0),
    ("March", 237.0, 120.0, 150.0),
    ("April", 73.0, 190.0, 50.0),
    ("May", 209.0, 130.0, 100.0),
    ("June", 214.0, 140.0, 160.0),
];

#[component]
pub fn ChartAreaStackedExpand() -> Element {
    let config = Chart::Config::new()
        .with_series("other", "Other", "var(--chart-3)")
        .with_series("mobile", "Mobile", "var(--chart-2)")
        .with_series("desktop", "Desktop", "var(--chart-1)");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .map(|(month, desktop, mobile, other)| {
            Chart::Datum::new(*month)
                .with_value("other", *other)
                .with_value("mobile", *mobile)
                .with_value("desktop", *desktop)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Area Chart - Stacked Expanded" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content {
                Chart::Container {
                    id: "area-stacked-expand",
                    config: config,
                    data: data.clone(),
                    AreaChart {
                        data: data,
                        series: vec!["other".to_owned(), "mobile".to_owned(), "desktop".to_owned()],
                        stack_mode: Some(StackMode::Expand),
                        padding: Some(Padding::new(12.0, 12.0, 30.0, 12.0)),
                        curve: Some(CurveKind::Natural),
                        gradient: false,
                        fill_opacity: 0.4,
                        series_fill_opacities: Some(vec![
                            ("other".to_owned(), 0.1),
                            ("mobile".to_owned(), 0.4),
                            ("desktop".to_owned(), 0.4),
                        ]),
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        x_category_format: AxisCategoryFormat::Truncate(3),
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            indicator: Chart::TooltipIndicator::Line,
                        }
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
