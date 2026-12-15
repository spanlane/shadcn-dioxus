use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{
    AxisCategoryFormat, BarChart, BarOrientation, Card, Chart, ChartConfig, ChartDatum,
};

const RAW_DATA: &[(&str, f64, &str)] = &[
    ("chrome", 275.0, "var(--color-chrome)"),
    ("safari", 200.0, "var(--color-safari)"),
    ("firefox", 187.0, "var(--color-firefox)"),
    ("edge", 173.0, "var(--color-edge)"),
    ("other", 90.0, "var(--color-other)"),
];

#[component]
pub fn ChartBarMixed() -> Element {
    let config = ChartConfig::new()
        .with_label("visitors", "Visitors")
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
        .with_series("other", "Other", "var(--chart-5)");

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(browser, visitors, fill)| {
            ChartDatum::new(*browser)
                .with_value("visitors", *visitors)
                .with_color(*fill)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Bar Chart - Mixed" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "bar-mixed",
                    config: config,
                    data: data.clone(),
                    BarChart {
                        data: data,
                        series: vec!["visitors".to_owned()],
                        orientation: BarOrientation::Horizontal,
                        bar_radius: 5.0,
                        show_grid: false,
                        show_x_axis: false,
                        show_y_axis: true,
                        y_category_format: AxisCategoryFormat::ConfigLabel,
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
