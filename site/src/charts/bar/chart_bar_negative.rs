use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{BarChart, BarLabelSource, Card, Chart, Padding};

const RAW_DATA: &[(&str, f64)] = &[
    ("January", 186.0),
    ("February", 205.0),
    ("March", -207.0),
    ("April", 173.0),
    ("May", -209.0),
    ("June", 214.0),
];

#[component]
pub fn ChartBarNegative() -> Element {
    let config = Chart::Config::new().with_label("visitors", "Visitors");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .map(|(month, visitors)| {
            let fill = if *visitors > 0.0 {
                "var(--chart-1)"
            } else {
                "var(--chart-2)"
            };
            Chart::Datum::new(*month)
                .with_value("visitors", *visitors)
                .with_color(fill)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Bar Chart - Negative" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "bar-negative",
                    config: config,
                    data: data.clone(),
                    BarChart {
                        data: data,
                        series: vec!["visitors".to_owned()],
                        padding: Some(Padding::new(5.0, 5.0, 5.0, 5.0)),
                        bar_radius: 0.0,
                        show_grid: true,
                        show_x_axis: false,
                        show_y_axis: false,
                        show_zero_rule: false,
                        show_labels: true,
                        label_source: BarLabelSource::Category,
                        label_inherit_bar_color: true,
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            hide_label: true,
                            hide_indicator: true,
                        }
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
