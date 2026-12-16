use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, CenterLabel, Chart, RadialChart};

#[component]
pub fn ChartRadialStacked() -> Element {
    let data = vec![
        Chart::Datum::new("january")
            .with_value("mobile", 570.0)
            .with_value("desktop", 1260.0),
    ];

    let config = Chart::Config::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Radial Chart - Stacked" }
                Card::Description { "January - June 2024" }
            }
            Card::Content { class: "flex flex-1 items-center pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square w-full max-w-[250px]",
                    RadialChart {
                        data,
                        series: vec!["mobile".into(), "desktop".into()],
                        start_angle: 90.0,
                        end_angle: -90.0,
                        inner_radius: 80.0,
                        outer_radius: 110.0,
                        corner_radius: Some(5.0),
                        show_track: false,
                        stacked: true,
                        below_marks: rsx! {
                            CenterLabel {
                                title: "1,830",
                                subtitle: "Visitors",
                                dy: Some(-16.0),
                                subtitle_dy: Some(20.0),
                                title_font_size: 24.0,
                                dominant_baseline: "alphabetic",
                            }
                        },
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            hide_label: true,
                        }
                    }
                }
            }
            Card::Footer { class: "flex-col gap-2 text-sm",
                div { class: "flex items-center gap-2 leading-none font-medium",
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
