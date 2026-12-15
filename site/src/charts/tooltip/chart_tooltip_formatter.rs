use dioxus::prelude::*;
use shadcn_dioxus::{
    AxisCategoryFormat, BarChart, BarCornerMode, Card, Chart, ChartConfig, ChartDatum,
    format_chart_number,
};

#[component]
pub fn ChartTooltipFormatter() -> Element {
    let data = vec![
        ChartDatum::new("2024-07-15")
            .with_value("running", 450.0)
            .with_value("swimming", 300.0)
            .with_meta("weekday", "Mon"),
        ChartDatum::new("2024-07-16")
            .with_value("running", 380.0)
            .with_value("swimming", 420.0)
            .with_meta("weekday", "Tue"),
        ChartDatum::new("2024-07-17")
            .with_value("running", 520.0)
            .with_value("swimming", 120.0)
            .with_meta("weekday", "Wed"),
        ChartDatum::new("2024-07-18")
            .with_value("running", 140.0)
            .with_value("swimming", 550.0)
            .with_meta("weekday", "Thu"),
        ChartDatum::new("2024-07-19")
            .with_value("running", 600.0)
            .with_value("swimming", 350.0)
            .with_meta("weekday", "Fri"),
        ChartDatum::new("2024-07-20")
            .with_value("running", 480.0)
            .with_value("swimming", 400.0)
            .with_meta("weekday", "Sat"),
    ];

    let config = ChartConfig::new()
        .with_series("running", "Running", "var(--chart-1)")
        .with_series("swimming", "Swimming", "var(--chart-2)");

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Tooltip - Formatter" }
                Card::Description { "Tooltip with custom formatter." }
            }
            Card::Content {
                Chart::Container {
                    config,
                    data: data.clone(),
                    BarChart {
                        data,
                        stacked: true,
                        bar_radius: 4.0,
                        corner_mode: BarCornerMode::StackEndpoints,
                        show_grid: false,
                        show_y_axis: false,
                        show_x_axis: true,
                        x_category_format: AxisCategoryFormat::MetaKey("weekday".to_owned()),
                    }
                    Chart::Tooltip {
                        cursor: false,
                        default_index: Some(1),
                        Chart::TooltipContent {
                            hide_label: true,
                            render_item: Some(Callback::new(
                                |(name, value, _datum, _idx): (String, f64, ChartDatum, usize)| {
                                    let label = match name.as_str() {
                                        "running" => "Running",
                                        "swimming" => "Swimming",
                                        other => other,
                                    };
                                    rsx! {
                                        div { class: "flex min-w-[130px] items-center text-xs text-muted-foreground",
                                            "{label}"
                                            div { class: "ml-auto flex items-baseline gap-0.5 font-mono font-medium text-foreground tabular-nums",
                                                "{format_chart_number(value)}"
                                                span { class: "font-normal text-muted-foreground", "kcal" }
                                            }
                                        }
                                    }
                                },
                            )),
                        }
                    }
                }
            }
        }
    }
}
