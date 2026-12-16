use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{
    BarChart, BarCornerMode, BarLabelSource, BarOrientation, Card, Chart, Padding,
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
pub fn ChartBarLabelCustom() -> Element {
    let config = Chart::Config::new()
        .with_series("desktop", "Desktop", "var(--chart-2)")
        .with_series("mobile", "Mobile", "var(--chart-2)")
        .with_series("label", "", "var(--background)");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .map(|(month, desktop)| Chart::Datum::new(*month).with_value("desktop", *desktop))
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Bar Chart - Custom Label" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "bar-label-custom",
                    config: config,
                    data: data.clone(),
                    BarChart {
                        data: data,
                        series: vec!["desktop".to_owned()],
                        orientation: BarOrientation::Horizontal,
                        bar_radius: 4.0,
                        corner_mode: BarCornerMode::All,
                        padding: Some(Padding::new(0.0, 16.0, 0.0, 0.0)),
                        show_grid: true,
                        show_x_axis: false,
                        show_y_axis: false,
                        show_labels: true,
                        label_source: BarLabelSource::Value,
                        label_offset: Some(8.0),
                        inside_label_source: Some(BarLabelSource::Category),
                        inside_label_color: Some("var(--color-label)".to_owned()),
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
