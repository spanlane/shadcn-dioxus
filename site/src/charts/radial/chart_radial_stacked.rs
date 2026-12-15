use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, CenterLabel, Chart, ChartConfig, ChartDatum, RadialChart};

#[component]
pub fn ChartRadialStacked() -> Element {
    let data = vec![
        ChartDatum::new("Desktop")
            .with_value("visitors", 1260.0)
            .with_meta("device", "desktop")
            .with_color("var(--color-desktop)"),
        ChartDatum::new("Mobile")
            .with_value("visitors", 570.0)
            .with_meta("device", "mobile")
            .with_color("var(--color-mobile)"),
    ];

    let config = ChartConfig::new()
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
                        value_key: "visitors",
                        start_angle: -90.0,
                        end_angle: 90.0,
                        inner_radius: 80.0,
                        outer_radius: 110.0,
                        corner_radius: Some(5.0),
                        stroke_width: Some(2.0),
                        stroke_color: "var(--card)",
                        show_track: false,
                        stacked: true,
                        below_marks: rsx! {
                            CenterLabel {
                                title: "1,830",
                                subtitle: "Visitors",
                                dy: Some(-12.0),
                                title_font_size: 24.0,
                            }
                        },
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            hide_label: true,
                            name_key: "device",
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
