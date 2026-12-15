use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, Chart, ChartConfig, ChartDatum, ChartTooltipIndicator, RadarChart};

#[component]
pub fn ChartRadarLinesOnly() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data = vec![
        ChartDatum::new("January")
            .with_value("desktop", 186.0)
            .with_value("mobile", 160.0),
        ChartDatum::new("February")
            .with_value("desktop", 185.0)
            .with_value("mobile", 170.0),
        ChartDatum::new("March")
            .with_value("desktop", 207.0)
            .with_value("mobile", 180.0),
        ChartDatum::new("April")
            .with_value("desktop", 173.0)
            .with_value("mobile", 160.0),
        ChartDatum::new("May")
            .with_value("desktop", 160.0)
            .with_value("mobile", 190.0),
        ChartDatum::new("June")
            .with_value("desktop", 174.0)
            .with_value("mobile", 204.0),
    ];

    rsx! {
        Card::Root {
            Card::Header { class: "items-center pb-4",
                Card::Title { "Radar Chart - Lines Only" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content { class: "pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    RadarChart {
                        data,
                        show_spokes: Some(false),
                        fill_opacity: 0.0,
                        stroke_width: 2.0,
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
