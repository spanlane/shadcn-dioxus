use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CenterLabel, Chart, PieChart, Select, SelectAlign, SelectItemData, format_chart_number,
};

const MONTHS: [(&str, &str, &str, f64); 5] = [
    ("january", "January", "var(--chart-1)", 186.0),
    ("february", "February", "var(--chart-2)", 305.0),
    ("march", "March", "var(--chart-3)", 237.0),
    ("april", "April", "var(--chart-4)", 173.0),
    ("may", "May", "var(--chart-5)", 209.0),
];

#[component]
pub fn ChartPieInteractive() -> Element {
    let mut active_month = use_signal(|| "january".to_string());

    let config = Chart::Config::new()
        .with_label("visitors", "Visitors")
        .with_label("desktop", "Desktop")
        .with_label("mobile", "Mobile")
        .with_series("january", "January", "var(--chart-1)")
        .with_series("february", "February", "var(--chart-2)")
        .with_series("march", "March", "var(--chart-3)")
        .with_series("april", "April", "var(--chart-4)")
        .with_series("may", "May", "var(--chart-5)");

    let data: Vec<Chart::Datum> = MONTHS
        .iter()
        .map(|(key, label, _chart_var, desktop)| {
            Chart::Datum::new(*label)
                .with_value("desktop", *desktop)
                .with_meta("month", *key)
                .with_color(format!("var(--color-{key})"))
        })
        .collect();

    let current_month = active_month();
    let active_index = MONTHS
        .iter()
        .position(|(key, _, _, _)| *key == current_month)
        .unwrap_or(0);
    let (_, active_label, active_color, active_visitors) = MONTHS[active_index];

    rsx! {
        Card::Root {
            class: "flex flex-col",
            "data-chart": "pie-interactive",
            Card::Header { class: "flex-row items-start space-y-0 pb-0",
                div { class: "grid gap-1",
                    Card::Title { "Pie Chart - Interactive" }
                    Card::Description { "January - June 2024" }
                }
                Select::Root {
                    value: current_month,
                    items: Some(
                        MONTHS
                            .iter()
                            .map(|(key, label, _, _)| SelectItemData::new(*key, *label, false))
                            .collect(),
                    ),
                    on_value_change: move |val: Option<String>| {
                        if let Some(v) = val {
                            active_month.set(v);
                        }
                    },
                    Select::Trigger {
                        class: "ml-auto h-9 w-[130px] rounded-lg pl-2.5",
                        "aria-label": "Select a value",
                        Select::Value {
                            placeholder: "Select month",
                            span { class: "flex items-center gap-2 text-xs",
                                span {
                                    class: "flex h-3 w-3 shrink-0 rounded-xs",
                                    style: "background-color: {active_color};",
                                }
                                "{active_label}"
                            }
                        }
                    }
                    Select::Content {
                        align: SelectAlign::End,
                        class: "rounded-xl",
                        Select::Group {
                            for (key, label, chart_color, _) in MONTHS {
                                Select::Item {
                                    key: "{key}",
                                    value: "{key}",
                                    text: "{label}",
                                    class: "rounded-lg [&_span]:flex",
                                    div { class: "flex items-center gap-2 text-xs",
                                        span {
                                            class: "flex h-3 w-3 shrink-0 rounded-xs",
                                            style: "background-color: {chart_color};",
                                        }
                                        "{label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Card::Content { class: "flex flex-1 justify-center pb-0",
                Chart::Container {
                    id: "pie-interactive",
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square w-full max-w-[300px]",
                    PieChart {
                        data,
                        value_key: "desktop",
                        inner_radius: 60.0,
                        outer_radius: 116.0,
                        start_angle: 90.0,
                        end_angle: -270.0,
                        active_index: Some(active_index),
                        active_outer_radius_offset: 10.0,
                        active_ring_offsets: Some((12.0, 25.0)),
                        show_labels: false,
                        below_marks: rsx! {
                            CenterLabel {
                                title: format_chart_number(active_visitors),
                                subtitle: "Visitors",
                                title_font_size: 30.0,
                                dominant_baseline: "middle",
                            }
                        },
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent { hide_label: true, name_key: "month" }
                    }
                }
            }
        }
    }
}
