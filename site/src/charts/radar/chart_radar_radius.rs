use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, Chart, ChartConfig, ChartDatum, ChartTooltipIndicator, RadarChart};

#[component]
pub fn ChartRadarRadius() -> Element {
    let config = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data = vec![
        ChartDatum::new("January")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("February")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("March")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
        ChartDatum::new("April")
            .with_value("desktop", 73.0)
            .with_value("mobile", 190.0),
        ChartDatum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0),
        ChartDatum::new("June")
            .with_value("desktop", 214.0)
            .with_value("mobile", 140.0),
    ];

    rsx! {
        Card::Root {
            Card::Header { class: "items-center pb-4",
                Card::Title { "Radar Chart - Radius Axis" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content { class: "pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    RadarChart {
                        data,
                        show_labels: false,
                        show_radius_axis: true,
                        radius_axis_angle_deg: Some(60.0),
                        fill_opacity: 0.6,
                        series_fill_opacities: Some(vec![
                            ("desktop".to_string(), 0.6),
                            ("mobile".to_string(), 0.8),
                        ]),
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
