use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{
    Card, Chart, ChartConfig, ChartDatum, PieChart, PieLabelPosition, PieLabelSource,
};

#[component]
pub fn ChartPieLabelCustom() -> Element {
    let config = ChartConfig::new()
        .with_label("visitors", "Visitors")
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
        .with_series("other", "Other", "var(--chart-5)");

    let data = vec![
        ChartDatum::new("Chrome")
            .with_value("visitors", 275.0)
            .with_meta("browser", "chrome")
            .with_color("var(--color-chrome)"),
        ChartDatum::new("Safari")
            .with_value("visitors", 200.0)
            .with_meta("browser", "safari")
            .with_color("var(--color-safari)"),
        ChartDatum::new("Firefox")
            .with_value("visitors", 187.0)
            .with_meta("browser", "firefox")
            .with_color("var(--color-firefox)"),
        ChartDatum::new("Edge")
            .with_value("visitors", 173.0)
            .with_meta("browser", "edge")
            .with_color("var(--color-edge)"),
        ChartDatum::new("Other")
            .with_value("visitors", 90.0)
            .with_meta("browser", "other")
            .with_color("var(--color-other)"),
    ];

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Pie Chart - Custom Label" }
                Card::Description { "January - June 2024" }
            }
            Card::Content { class: "flex-1 pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px] px-0",
                    PieChart {
                        data,
                        value_key: "visitors",
                        outer_radius: 75.0,
                        show_labels: true,
                        label_position: PieLabelPosition::Outside,
                        label_source: PieLabelSource::Value,
                        show_label_line: false,
                        label_color: "var(--foreground)",
                    }
                    Chart::Tooltip {
                        Chart::TooltipContent { name_key: "visitors", hide_label: true }
                    }
                }
            }
            Card::Footer { class: "flex-col gap-2 text-sm",
                div { class: "flex items-center gap-2 leading-none font-medium",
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
