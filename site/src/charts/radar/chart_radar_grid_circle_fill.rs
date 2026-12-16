use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, Chart, RadarChart, RadarGridShape};

#[component]
pub fn ChartRadarGridCircleFill() -> Element {
    let config = Chart::Config::new().with_series("desktop", "Desktop", "var(--chart-1)");

    let data = vec![
        Chart::Datum::new("January").with_value("desktop", 186.0),
        Chart::Datum::new("February").with_value("desktop", 285.0),
        Chart::Datum::new("March").with_value("desktop", 237.0),
        Chart::Datum::new("April").with_value("desktop", 203.0),
        Chart::Datum::new("May").with_value("desktop", 209.0),
        Chart::Datum::new("June").with_value("desktop", 264.0),
    ];

    rsx! {
        Card::Root {
            Card::Header { class: "items-center pb-4",
                Card::Title { "Radar Chart - Grid Circle Filled" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content { class: "pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    RadarChart {
                        data,
                        grid_shape: RadarGridShape::Circle,
                        grid_fill: "var(--color-desktop)",
                        grid_fill_opacity: Some(1.0),
                        grid_opacity: Some(0.2),
                        fill_opacity: 0.5,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {}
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
