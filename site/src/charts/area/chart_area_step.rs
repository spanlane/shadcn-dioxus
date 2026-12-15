use dioxus::prelude::*;
use dioxus_icons::lucide::{Activity, TrendingUp};
use shadcn_dioxus::{
    AreaChart, AxisCategoryFormat, Card, Chart, ChartColor, ChartConfig, ChartDatum,
    ChartSeriesConfig, CurveKind,
};

const RAW_DATA: &[(&str, f64)] = &[
    ("January", 186.0),
    ("February", 305.0),
    ("March", 237.0),
    ("April", 73.0),
    ("May", 209.0),
    ("June", 214.0),
];

#[component]
pub fn ChartAreaStep() -> Element {
    let mut config = ChartConfig::new();
    config.insert(
        "desktop",
        ChartSeriesConfig::new("Desktop")
            .with_color(ChartColor::static_color("var(--chart-1)"))
            .with_icon_key("activity"),
    );

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(month, desktop)| ChartDatum::new(*month).with_value("desktop", *desktop))
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Area Chart - Step" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content {
                Chart::Container {
                    id: "area-step",
                    config: config,
                    data: data.clone(),
                    AreaChart {
                        data: data,
                        curve: Some(CurveKind::Step),
                        gradient: false,
                        fill_opacity: 0.4,
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        x_category_format: AxisCategoryFormat::Truncate(3),
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            hide_label: true,
                            icon_renderer: Callback::new(|_: String| {
                                rsx! { Activity { class: "h-3 w-3" } }
                            }),
                        }
                    }
                }
            }
            Card::Footer {
                div { class: "flex w-full items-start gap-2 text-sm",
                    div { class: "grid gap-2",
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
    }
}
