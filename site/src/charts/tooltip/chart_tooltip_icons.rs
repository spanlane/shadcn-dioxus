use dioxus::prelude::*;
use dioxus_icons::lucide::{Footprints, WavesHorizontal};
use shadcn_dioxus::{AxisCategoryFormat, BarChart, BarCornerMode, Card, Chart};

#[component]
pub fn ChartTooltipIcons() -> Element {
    let data = vec![
        Chart::Datum::new("2024-07-15")
            .with_value("running", 450.0)
            .with_value("swimming", 300.0)
            .with_meta("weekday", "Mon"),
        Chart::Datum::new("2024-07-16")
            .with_value("running", 380.0)
            .with_value("swimming", 420.0)
            .with_meta("weekday", "Tue"),
        Chart::Datum::new("2024-07-17")
            .with_value("running", 520.0)
            .with_value("swimming", 120.0)
            .with_meta("weekday", "Wed"),
        Chart::Datum::new("2024-07-18")
            .with_value("running", 140.0)
            .with_value("swimming", 550.0)
            .with_meta("weekday", "Thu"),
        Chart::Datum::new("2024-07-19")
            .with_value("running", 600.0)
            .with_value("swimming", 350.0)
            .with_meta("weekday", "Fri"),
        Chart::Datum::new("2024-07-20")
            .with_value("running", 480.0)
            .with_value("swimming", 400.0)
            .with_meta("weekday", "Sat"),
    ];

    let mut config = Chart::Config::new();
    config.insert(
        "running",
        Chart::SeriesConfig::new("Running")
            .with_color(Chart::Color::static_color("var(--chart-1)"))
            .with_icon_key("running"),
    );
    config.insert(
        "swimming",
        Chart::SeriesConfig::new("Swimming")
            .with_color(Chart::Color::static_color("var(--chart-2)"))
            .with_icon_key("swimming"),
    );

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Tooltip - Icons" }
                Card::Description { "Tooltip with icons." }
            }
            Card::Content {
                Chart::Container {
                    config,
                    data: data.clone(),
                    BarChart {
                        data,
                        stacked: true,
                        bar_radius: 4.0,
                        corner_mode: BarCornerMode::StackEndpoints,
                        show_grid: false,
                        show_y_axis: false,
                        show_x_axis: true,
                        x_category_format: AxisCategoryFormat::MetaKey("weekday".to_owned()),
                    }
                    Chart::Tooltip {
                        cursor: false,
                        default_index: Some(1),
                        Chart::TooltipContent {
                            hide_label: true,
                            icon_renderer: Some(Callback::new(|icon_key: String| {
                                match icon_key.as_str() {
                                    "running" => rsx! { Footprints {} },
                                    _ => rsx! { WavesHorizontal {} },
                                }
                            })),
                        }
                    }
                }
            }
        }
    }
}
