use dioxus::prelude::*;
use shadcn_dioxus::{Card, Chart, PieChart};

#[component]
pub fn ChartPieLegend() -> Element {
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
            .with_value("visitors", 187.0)
            .with_meta("browser", "firefox")
            .with_color("var(--color-firefox)"),
        Chart::Datum::new("Edge")
            .with_value("visitors", 173.0)
            .with_meta("browser", "edge")
            .with_color("var(--color-edge)"),
        Chart::Datum::new("Other")
            .with_value("visitors", 90.0)
            .with_meta("browser", "other")
            .with_color("var(--color-other)"),
    ];

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Pie Chart - Legend" }
                Card::Description { "January - June 2024" }
            }
            Card::Content { class: "flex-1 pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[300px]",
                    PieChart {
                        data,
                        value_key: "visitors",
                        outer_radius: 96.0,
                        start_angle: 90.0,
                        end_angle: -270.0,
                        show_labels: false,
                    }
                    Chart::Legend {
                        Chart::LegendContent {
                            name_key: "browser",
                            class: "-translate-y-2 flex-wrap gap-2 *:basis-1/4 *:justify-center",
                        }
                    }
                }
            }
        }
    }
}
