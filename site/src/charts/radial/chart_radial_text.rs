use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{Card, CenterLabel, Chart, RadialChart};

#[component]
pub fn ChartRadialText() -> Element {
    let data = vec![
        Chart::Datum::new("Safari")
            .with_value("visitors", 200.0)
            .with_meta("browser", "safari")
            .with_color("var(--color-safari)"),
    ];

    let config = Chart::Config::new()
        .with_label("visitors", "Visitors")
        .with_series("safari", "Safari", "var(--chart-2)");

    rsx! {
        Card::Root { class: "flex flex-col",
            Card::Header { class: "items-center pb-0",
                Card::Title { "Radial Chart - Text" }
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
                        start_angle: 90.0,
                        end_angle: -160.0,
                        inner_radius: 80.0,
                        outer_radius: 90.0,
                        track_inner_radius: Some(80.0),
                        track_outer_radius: Some(90.0),
                        corner_radius: Some(10.0),
                        show_track: true,
                        full_track: true,
                        above_marks: rsx! {
                            CenterLabel {
                                title: "200",
                                subtitle: "Visitors",
                                title_font_size: 36.0,
                                dominant_baseline: "middle",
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
