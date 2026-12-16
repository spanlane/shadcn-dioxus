use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{AxisCategoryFormat, Card, Chart, CurveKind, LineChart, Padding};

const RAW_DATA: &[(&str, f64)] = &[
    ("January", 186.0),
    ("February", 305.0),
    ("March", 237.0),
    ("April", 73.0),
    ("May", 209.0),
    ("June", 214.0),
];

#[component]
pub fn ChartLineDotsCustom() -> Element {
    let config = Chart::Config::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .map(|(month, desktop)| Chart::Datum::new(*month).with_value("desktop", *desktop))
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Line Chart - Custom Dots" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "line-dots-custom",
                    config: config,
                    data: data.clone(),
                    LineChart {
                        data: data,
                        series: vec!["desktop".to_owned()],
                        padding: Some(Padding::new(0.0, 12.0, 30.0, 12.0)),
                        curve: Some(CurveKind::Natural),
                        stroke_width: 2.0,
                        show_dots: true,
                        dot_renderer: Callback::new(move |(idx, x, y, _color): (usize, f64, f64, String)| {
                            let cx = format!("{x:.2}");
                            let cy = format!("{y:.2}");
                            let y_top_1 = format!("{:.2}", y - 9.0);
                            let y_top_2 = format!("{:.2}", y - 3.0);
                            let y_bot_1 = format!("{:.2}", y + 3.0);
                            let y_bot_2 = format!("{:.2}", y + 9.0);
                            rsx! {
                                g { key: "custom-dot-{idx}",
                                    circle {
                                        cx: "{cx}",
                                        cy: "{cy}",
                                        r: "4",
                                        fill: "currentColor",
                                        style: "color: var(--background);",
                                    }
                                    g {
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        style: "color: var(--color-desktop);",
                                        line { x1: "{cx}", y1: "{y_top_1}", x2: "{cx}", y2: "{y_top_2}" }
                                        circle { cx: "{cx}", cy: "{cy}", r: "3" }
                                        line { x1: "{cx}", y1: "{y_bot_1}", x2: "{cx}", y2: "{y_bot_2}" }
                                    }
                                }
                            }
                        }),
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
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
