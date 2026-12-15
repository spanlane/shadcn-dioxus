use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{
    AxisCategoryFormat, BarChart, BarLabelSource, Card, Chart, ChartConfig, ChartDatum, Padding,
};

const RAW_DATA: &[(&str, f64)] = &[
    ("January", 186.0),
    ("February", 305.0),
    ("March", 237.0),
    ("April", 73.0),
    ("May", 209.0),
    ("June", 214.0),
];

#[component]
pub fn ChartBarLabel() -> Element {
    let config = ChartConfig::new().with_series("desktop", "Desktop", "var(--chart-1)");

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(month, desktop)| ChartDatum::new(*month).with_value("desktop", *desktop))
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Bar Chart - Label" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "bar-label",
                    config: config,
                    data: data.clone(),
                    BarChart {
                        data: data,
                        bar_radius: 8.0,
                        padding: Some(Padding {
                            top: 24.0,
                            right: 12.0,
                            bottom: 28.0,
                            left: 12.0,
                        }),
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        show_labels: true,
                        label_source: BarLabelSource::Value,
                        label_offset: Some(12.0),
                        x_category_format: AxisCategoryFormat::Truncate(3),
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent { hide_label: true }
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
