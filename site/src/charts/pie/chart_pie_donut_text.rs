use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, CenterLabel, Chart, PieChart, format_chart_number};

#[component]
pub fn ChartPieDonutText() -> Element {
    let config = Chart::Config::new()
        .with_label("visitors", "Visitors")
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
        .with_series("other", "Other", "var(--chart-5)");

    let data = vec![
        Chart::Datum::new("Chrome")
            .with_value("visitors", 275.0)
            .with_meta("browser", "chrome")
            .with_color("var(--color-chrome)"),
        Chart::Datum::new("Safari")
            .with_value("visitors", 200.0)
            .with_meta("browser", "safari")
            .with_color("var(--color-safari)"),
        Chart::Datum::new("Firefox")
            .with_value("visitors", 287.0)
            .with_meta("browser", "firefox")
            .with_color("var(--color-firefox)"),
        Chart::Datum::new("Edge")
            .with_value("visitors", 173.0)
            .with_meta("browser", "edge")
            .with_color("var(--color-edge)"),
        Chart::Datum::new("Other")
            .with_value("visitors", 190.0)
            .with_meta("browser", "other")
            .with_color("var(--color-other)"),
    ];

    let total_visitors: f64 = data.iter().map(|d| d.value_for("visitors")).sum();

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Pie Chart - Donut with Text" }
                Card::Description { "January - June 2024" }
            }
            Card::Content { class: "flex-1 pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    PieChart {
                        data,
                        value_key: "visitors",
                        inner_radius: 60.0,
                        outer_radius: 96.0,
                        start_angle: 90.0,
                        end_angle: -270.0,
                        show_labels: false,
                        above_marks: rsx! {
                            CenterLabel {
                                title: format_chart_number(total_visitors),
                                subtitle: "Visitors",
                                title_font_size: 30.0,
                                dominant_baseline: "middle",
                            }
                        },
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent { hide_label: true, name_key: "browser" }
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
