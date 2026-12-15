use dioxus::prelude::*;
use shadcn_dioxus::{
    AxisCategoryFormat, BarChart, BarCornerMode, Card, Chart, ChartConfig, ChartDatum,
};

fn format_long_date(iso: &str) -> String {
    let mut parts = iso.split('-');
    let Some(year) = parts.next() else {
        return iso.to_owned();
    };
    let Some(month_num) = parts.next().and_then(|m| m.parse::<u32>().ok()) else {
        return iso.to_owned();
    };
    let Some(day_num) = parts.next().and_then(|d| d.parse::<u32>().ok()) else {
        return iso.to_owned();
    };
    let month_name = match month_num {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => return iso.to_owned(),
    };
    format!("{month_name} {day_num}, {year}")
}

#[component]
pub fn ChartTooltipLabelFormatter() -> Element {
    let data = vec![
        ChartDatum::new("2024-07-15")
            .with_value("running", 450.0)
            .with_value("swimming", 300.0)
            .with_meta("weekday", "Mon"),
        ChartDatum::new("2024-07-16")
            .with_value("running", 380.0)
            .with_value("swimming", 420.0)
            .with_meta("weekday", "Tue"),
        ChartDatum::new("2024-07-17")
            .with_value("running", 520.0)
            .with_value("swimming", 120.0)
            .with_meta("weekday", "Wed"),
        ChartDatum::new("2024-07-18")
            .with_value("running", 140.0)
            .with_value("swimming", 550.0)
            .with_meta("weekday", "Thu"),
        ChartDatum::new("2024-07-19")
            .with_value("running", 600.0)
            .with_value("swimming", 350.0)
            .with_meta("weekday", "Fri"),
        ChartDatum::new("2024-07-20")
            .with_value("running", 480.0)
            .with_value("swimming", 400.0)
            .with_meta("weekday", "Sat"),
    ];

    let config = ChartConfig::new()
        .with_series("running", "Running", "var(--chart-1)")
        .with_series("swimming", "Swimming", "var(--chart-2)");

    rsx! {
        Card::Root {
            Card::Header {
                Card::Title { "Tooltip - Label Formatter" }
                Card::Description { "Tooltip with label formatter." }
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
                            label_formatter: Some(Callback::new(
                                |(value, _datum): (String, ChartDatum)| format_long_date(&value),
                            )),
                        }
                    }
                }
            }
        }
    }
}
