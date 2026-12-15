use dioxus::prelude::*;
use dioxus_icons::lucide::TrendingUp;
use shadcn_dioxus::{
    BarLabelSource, Card, Chart, ChartConfig, ChartDatum, ChartTooltipIndicator, CurveKind,
    LineChart, Padding,
};

const RAW_DATA: &[(&str, f64, &str)] = &[
    ("chrome", 275.0, "var(--color-chrome)"),
    ("safari", 200.0, "var(--color-safari)"),
    ("firefox", 187.0, "var(--color-firefox)"),
    ("edge", 173.0, "var(--color-edge)"),
    ("other", 90.0, "var(--color-other)"),
];

#[component]
pub fn ChartLineLabelCustom() -> Element {
    let config = ChartConfig::new()
        .with_series("visitors", "Visitors", "var(--chart-2)")
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
        .with_series("other", "Other", "var(--chart-5)");

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(browser, visitors, fill)| {
            ChartDatum::new(*browser)
                .with_value("visitors", *visitors)
                .with_color(*fill)
        })
        .collect();

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Line Chart - Custom Label" }
                Card::Description { "January - June 2024" }
            }
            Card::Content {
                Chart::Container {
                    id: "line-label-custom",
                    config: config,
                    data: data.clone(),
                    LineChart {
                        data: data,
                        series: vec!["visitors".to_owned()],
                        curve: Some(CurveKind::Natural),
                        stroke_width: 2.0,
                        show_dots: true,
                        dot_radius: 4.0,
                        show_labels: true,
                        label_source: BarLabelSource::Category,
                        label_offset: Some(12.0),
                        label_format: Callback::new(|key: String| match key.as_str() {
                            "chrome" => "Chrome".to_owned(),
                            "safari" => "Safari".to_owned(),
                            "firefox" => "Firefox".to_owned(),
                            "edge" => "Edge".to_owned(),
                            "other" => "Other".to_owned(),
                            _ => key,
                        }),
                        padding: Some(Padding {
                            top: 24.0,
                            right: 24.0,
                            bottom: 12.0,
                            left: 24.0,
                        }),
                        show_grid: true,
                        show_x_axis: false,
                        show_y_axis: false,
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            indicator: ChartTooltipIndicator::Line,
                            name_key: "visitors",
                            hide_label: true,
                        }
                    }
                }
            }
            Card::Footer { class: "flex-col items-start gap-2 text-sm",
                div { class: "flex gap-2 leading-none font-medium",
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
