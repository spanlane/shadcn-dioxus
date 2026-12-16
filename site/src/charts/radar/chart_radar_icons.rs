use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowDownFromLine, ArrowUpFromLine, TrendingUp};
use shadcn_dioxus::{Card, Chart, RadarChart};

#[component]
pub fn ChartRadarIcons() -> Element {
    let mut config = Chart::Config::new();
    config.insert(
        "desktop",
        Chart::SeriesConfig::new("Desktop")
            .with_color(Chart::Color::static_color("var(--chart-1)"))
            .with_icon_key("desktop"),
    );
    config.insert(
        "mobile",
        Chart::SeriesConfig::new("Mobile")
            .with_color(Chart::Color::static_color("var(--chart-2)"))
            .with_icon_key("mobile"),
    );

    let data = vec![
        Chart::Datum::new("January")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        Chart::Datum::new("February")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        Chart::Datum::new("March")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
        Chart::Datum::new("April")
            .with_value("desktop", 73.0)
            .with_value("mobile", 190.0),
        Chart::Datum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0),
        Chart::Datum::new("June")
            .with_value("desktop", 214.0)
            .with_value("mobile", 140.0),
    ];

    let render_icon = Callback::new(|key: String| match key.as_str() {
        "desktop" => rsx! { ArrowDownFromLine {} },
        _ => rsx! { ArrowUpFromLine {} },
    });

    rsx! {
        Card::Root {
            Card::Header { class: "items-center pb-4",
                Card::Title { "Radar Chart - Icons" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content {
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    RadarChart {
                        data,
                        fill_opacity: 0.6,
                        series_fill_opacities: Some(vec![("mobile".into(), 1.0)]),
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            indicator: Chart::TooltipIndicator::Line,
                            icon_renderer: Some(render_icon),
                        }
                    }
                    Chart::Legend {
                        Chart::LegendContent {
                            class: "absolute inset-x-0 -bottom-4 pt-0",
                            icon_renderer: Some(render_icon),
                        }
                    }
                }
            }
            Card::Footer { class: "flex-col gap-2 pt-4 text-sm",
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
