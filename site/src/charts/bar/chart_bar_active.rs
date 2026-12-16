use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{AxisCategoryFormat, BarChart, BarCornerMode, Card, Chart};

const RAW_DATA: &[(&str, f64, &str)] = &[
    ("chrome", 187.0, "var(--color-chrome)"),
    ("safari", 200.0, "var(--color-safari)"),
    ("firefox", 275.0, "var(--color-firefox)"),
    ("edge", 173.0, "var(--color-edge)"),
    ("other", 90.0, "var(--color-other)"),
];

const ACTIVE_INDEX: usize = 2;

#[component]
pub fn ChartBarActive() -> Element {
    let config = Chart::Config::new()
        .with_label("visitors", "Visitors")
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
        .with_series("other", "Other", "var(--chart-5)");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .map(|(browser, visitors, fill)| {
            Chart::Datum::new(*browser)
                .with_value("visitors", *visitors)
                .with_color(*fill)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Bar Chart - Active" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "bar-active",
                    config: config,
                    data: data.clone(),
                    BarChart {
                        data: data,
                        series: vec!["visitors".to_owned()],
                        bar_radius: 8.0,
                        corner_mode: BarCornerMode::All,
                        active_index: Some(ACTIVE_INDEX),
                        active_fill_opacity: Some(0.8),
                        active_stroke_width: Some(2.0),
                        active_stroke_dasharray: Some("4".to_owned()),
                        active_stroke_dashoffset: Some(4.0),
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        x_category_format: AxisCategoryFormat::ConfigLabel,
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
