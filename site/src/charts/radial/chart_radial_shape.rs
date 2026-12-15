use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, CenterLabel, Chart, ChartConfig, ChartDatum, RadialChart};

#[component]
pub fn ChartRadialShape() -> Element {
    let data = vec![
        ChartDatum::new("Safari")
            .with_value("visitors", 1260.0)
            .with_meta("browser", "safari")
            .with_color("var(--color-safari)"),
    ];

    let config = ChartConfig::new()
        .with_label("visitors", "Visitors")
        .with_series("safari", "Safari", "var(--chart-2)");

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Radial Chart - Shape" }
                Card::Description { "January - June 2024" }
            }
            Card::Content { class: "flex-1 pb-0",
                Chart::Container {
                    config,
                    data: data.clone(),
                    class: "mx-auto aspect-square max-h-[250px]",
                    RadialChart {
                        data,
                        value_key: "visitors",
                        max_value: Some(4536.0),
                        start_angle: 0.0,
                        end_angle: 360.0,
                        inner_radius: 65.0,
                        outer_radius: 95.0,
                        track_inner_radius: Some(74.0),
                        track_outer_radius: Some(86.0),
                        show_track: true,
                        below_marks: rsx! {
                            CenterLabel {
                                title: "1,260",
                                subtitle: "Visitors",
                                title_font_size: 36.0,
                            }
                        },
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
