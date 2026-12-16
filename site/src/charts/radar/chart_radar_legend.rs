use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, Chart, RadarChart};

#[component]
pub fn ChartRadarLegend() -> Element {
    let config = Chart::Config::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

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

    rsx! {
        Card::Root {
            Card::Header { class: "items-center",
                Card::Title { "Radar Chart - Legend" }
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
                        Chart::TooltipContent { indicator: Chart::TooltipIndicator::Line }
                    }
                    Chart::Legend {
                        Chart::LegendContent { class: "absolute inset-x-0 -bottom-4 pt-0" }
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
