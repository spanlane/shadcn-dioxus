use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, Chart, ChartConfig, ChartDatum, ChartTooltipIndicator, RadarChart};

const MONTHLY_ROWS: [(&str, f64, f64); 6] = [
    ("January", 186.0, 80.0),
    ("February", 305.0, 200.0),
    ("March", 237.0, 120.0),
    ("April", 73.0, 190.0),
    ("May", 209.0, 130.0),
    ("June", 214.0, 140.0),
];

#[component]
pub fn ChartRadarLabelCustom() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data: Vec<ChartDatum> = MONTHLY_ROWS
        .iter()
        .map(|(month, desktop, mobile)| {
            ChartDatum::new(*month)
                .with_value("desktop", *desktop)
                .with_value("mobile", *mobile)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header { class: "items-center pb-4",
                Card::Title { "Radar Chart - Custom Label" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content { class: "pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    RadarChart {
                        data,
                        fill_opacity: 0.6,
                        series_fill_opacities: Some(vec![
                            ("desktop".to_string(), 0.6),
                            ("mobile".to_string(), 0.8),
                        ]),
                        spoke_label_renderer: Some(Callback::new(
                            move |(idx, month, x, y, anchor): (usize, String, f64, f64, String)| {
                                let (desktop, mobile) = MONTHLY_ROWS
                                    .get(idx)
                                    .map(|(_, d, m)| (*d as i64, *m as i64))
                                    .unwrap_or((0, 0));
                                let y_pos = if idx == 0 { y - 10.0 } else { y };
                                rsx! {
                                    text {
                                        x: "{x:.2}",
                                        y: "{y_pos:.2}",
                                        text_anchor: "{anchor}",
                                        font_size: "13",
                                        font_weight: "500",
                                        style: "color: var(--foreground);",
                                        fill: "currentColor",
                                        tspan { "{desktop}" }
                                        tspan {
                                            style: "color: var(--muted-foreground);",
                                            fill: "currentColor",
                                            "/"
                                        }
                                        tspan { "{mobile}" }
                                        tspan {
                                            x: "{x:.2}",
                                            dy: "14",
                                            font_size: "12",
                                            style: "color: var(--muted-foreground);",
                                            fill: "currentColor",
                                            "{month}"
                                        }
                                    }
                                }
                            },
                        )),
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent { indicator: ChartTooltipIndicator::Line }
                    }
                }
            }
            Card::Footer { class: "flex-col gap-2 text-sm",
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
