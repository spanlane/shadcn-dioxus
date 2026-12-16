use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, Chart, PieChart, PieSecondaryRing};

#[component]
pub fn ChartPieStacked() -> Element {
    let config = Chart::Config::new()
        .with_label("visitors", "Visitors")
        .with_label("desktop", "Desktop")
        .with_label("mobile", "Mobile")
        .with_series("january", "January", "var(--chart-1)")
        .with_series("february", "February", "var(--chart-2)")
        .with_series("march", "March", "var(--chart-3)")
        .with_series("april", "April", "var(--chart-4)")
        .with_series("may", "May", "var(--chart-5)");

    let data = vec![
        Chart::Datum::new("January")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0)
            .with_meta("month", "january")
            .with_color("var(--color-january)"),
        Chart::Datum::new("February")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0)
            .with_meta("month", "february")
            .with_color("var(--color-february)"),
        Chart::Datum::new("March")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0)
            .with_meta("month", "march")
            .with_color("var(--color-march)"),
        Chart::Datum::new("April")
            .with_value("desktop", 173.0)
            .with_value("mobile", 190.0)
            .with_meta("month", "april")
            .with_color("var(--color-april)"),
        Chart::Datum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0)
            .with_meta("month", "may")
            .with_color("var(--color-may)"),
    ];

    let label_cfg = config.clone();

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Pie Chart - Stacked" }
                Card::Description { "January - June 2024" }
            }
            Card::Content { class: "flex-1 pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    PieChart {
                        data,
                        value_key: "desktop",
                        outer_radius: 60.0,
                        start_angle: 90.0,
                        end_angle: -270.0,
                        show_labels: false,
                        secondary_rings: vec![PieSecondaryRing {
                            value_key: "mobile".to_string(),
                            inner_radius: 70.0,
                            outer_radius: 90.0,
                            start_angle: 90.0,
                            end_angle: -270.0,
                            ..Default::default()
                        }],
                    }
                    Chart::Tooltip {
                        Chart::TooltipContent {
                            label_key: "visitors",
                            name_key: "month",
                            indicator: Chart::TooltipIndicator::Line,
                            label_formatter: Callback::new(move |(_lbl, scoped): (String, Chart::Datum)| {
                                let ring_key = scoped
                                    .values
                                    .first()
                                    .map(|(k, _)| k.as_str())
                                    .unwrap_or("visitors");
                                label_cfg
                                    .get(ring_key)
                                    .map(|entry| entry.label.clone())
                                    .unwrap_or_else(|| "Visitors".to_string())
                            }),
                        }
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
