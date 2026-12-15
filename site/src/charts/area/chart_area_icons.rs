use dioxus::prelude::*;
use dioxus_icons::lucide::{TrendingDown, TrendingUp};
use shadcn_dioxus::{
    AreaChart, AxisCategoryFormat, Card, Chart, ChartColor, ChartConfig, ChartDatum,
    ChartSeriesConfig, ChartTooltipIndicator, CurveKind,
};

const RAW_DATA: &[(&str, f64, f64)] = &[
    ("January", 186.0, 80.0),
    ("February", 305.0, 200.0),
    ("March", 237.0, 120.0),
    ("April", 73.0, 190.0),
    ("May", 209.0, 130.0),
    ("June", 214.0, 140.0),
];

#[component]
pub fn ChartAreaIcons() -> Element {
    let mut config = ChartConfig::new();
    config.insert(
        "desktop",
        ChartSeriesConfig::new("Desktop")
            .with_color(ChartColor::static_color("var(--chart-1)"))
            .with_icon_key("desktop"),
    );
    config.insert(
        "mobile",
        ChartSeriesConfig::new("Mobile")
            .with_color(ChartColor::static_color("var(--chart-2)"))
            .with_icon_key("mobile"),
    );

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(month, desktop, mobile)| {
            ChartDatum::new(*month)
                .with_value("desktop", *desktop)
                .with_value("mobile", *mobile)
        })
        .collect();

    let render_icon = Callback::new(|key: String| match key.as_str() {
        "desktop" => rsx! { TrendingDown { class: "h-3 w-3" } },
        _ => rsx! { TrendingUp { class: "h-3 w-3" } },
    });

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Area Chart - Icons" }
                Card::Description { "Showing total visitors for the last 6 months" }
            }
            Card::Content {
                Chart::Container {
                    id: "area-icons",
                    config: config,
                    data: data.clone(),
                    AreaChart {
                        data: data,
                        series: vec!["mobile".to_owned(), "desktop".to_owned()],
                        stacked: true,
                        curve: Some(CurveKind::Natural),
                        gradient: false,
                        fill_opacity: 0.4,
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        x_category_format: AxisCategoryFormat::Truncate(3),
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            indicator: ChartTooltipIndicator::Line,
                            icon_renderer: render_icon,
                        }
                    }
                    Chart::Legend {
                        Chart::LegendContent {
                            icon_renderer: render_icon,
                        }
                    }
                }
            }
            Card::Footer {
                div { class: "flex w-full items-start gap-2 text-sm",
                    div { class: "grid gap-2",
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
    }
}
