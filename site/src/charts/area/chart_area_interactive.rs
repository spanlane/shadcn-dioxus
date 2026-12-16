use dioxus::prelude::*;
use shadcn_dioxus::{AreaChart, Card, Chart, CurveKind, Select, SelectItemData};

const RAW_DATA: &[(&str, f64, f64)] = &[
    ("2024-04-01", 222.0, 150.0),
    ("2024-04-02", 97.0, 180.0),
    ("2024-04-03", 167.0, 120.0),
    ("2024-04-04", 242.0, 260.0),
    ("2024-04-05", 373.0, 290.0),
    ("2024-04-06", 301.0, 340.0),
    ("2024-04-07", 245.0, 180.0),
    ("2024-04-08", 409.0, 320.0),
    ("2024-04-09", 59.0, 110.0),
    ("2024-04-10", 261.0, 190.0),
    ("2024-04-11", 327.0, 350.0),
    ("2024-04-12", 292.0, 210.0),
    ("2024-04-13", 342.0, 380.0),
    ("2024-04-14", 137.0, 220.0),
    ("2024-04-15", 120.0, 170.0),
    ("2024-04-16", 138.0, 190.0),
    ("2024-04-17", 446.0, 360.0),
    ("2024-04-18", 364.0, 410.0),
    ("2024-04-19", 243.0, 180.0),
    ("2024-04-20", 89.0, 150.0),
    ("2024-04-21", 137.0, 200.0),
    ("2024-04-22", 224.0, 170.0),
    ("2024-04-23", 138.0, 230.0),
    ("2024-04-24", 387.0, 290.0),
    ("2024-04-25", 215.0, 250.0),
    ("2024-04-26", 75.0, 130.0),
    ("2024-04-27", 383.0, 420.0),
    ("2024-04-28", 122.0, 180.0),
    ("2024-04-29", 315.0, 240.0),
    ("2024-04-30", 454.0, 380.0),
    ("2024-05-01", 165.0, 220.0),
    ("2024-05-02", 293.0, 310.0),
    ("2024-05-03", 247.0, 190.0),
    ("2024-05-04", 385.0, 420.0),
    ("2024-05-05", 481.0, 390.0),
    ("2024-05-06", 498.0, 520.0),
    ("2024-05-07", 388.0, 300.0),
    ("2024-05-08", 149.0, 210.0),
    ("2024-05-09", 227.0, 180.0),
    ("2024-05-10", 293.0, 330.0),
    ("2024-05-11", 335.0, 270.0),
    ("2024-05-12", 197.0, 240.0),
    ("2024-05-13", 197.0, 160.0),
    ("2024-05-14", 448.0, 490.0),
    ("2024-05-15", 473.0, 380.0),
    ("2024-05-16", 338.0, 400.0),
    ("2024-05-17", 499.0, 420.0),
    ("2024-05-18", 315.0, 350.0),
    ("2024-05-19", 235.0, 180.0),
    ("2024-05-20", 177.0, 230.0),
    ("2024-05-21", 82.0, 140.0),
    ("2024-05-22", 81.0, 120.0),
    ("2024-05-23", 252.0, 290.0),
    ("2024-05-24", 294.0, 220.0),
    ("2024-05-25", 201.0, 250.0),
    ("2024-05-26", 213.0, 170.0),
    ("2024-05-27", 420.0, 460.0),
    ("2024-05-28", 233.0, 190.0),
    ("2024-05-29", 78.0, 130.0),
    ("2024-05-30", 340.0, 280.0),
    ("2024-05-31", 178.0, 230.0),
    ("2024-06-01", 178.0, 200.0),
    ("2024-06-02", 470.0, 410.0),
    ("2024-06-03", 103.0, 160.0),
    ("2024-06-04", 439.0, 380.0),
    ("2024-06-05", 88.0, 140.0),
    ("2024-06-06", 294.0, 250.0),
    ("2024-06-07", 323.0, 370.0),
    ("2024-06-08", 385.0, 320.0),
    ("2024-06-09", 438.0, 480.0),
    ("2024-06-10", 155.0, 200.0),
    ("2024-06-11", 92.0, 150.0),
    ("2024-06-12", 492.0, 420.0),
    ("2024-06-13", 81.0, 130.0),
    ("2024-06-14", 426.0, 380.0),
    ("2024-06-15", 307.0, 350.0),
    ("2024-06-16", 371.0, 310.0),
    ("2024-06-17", 475.0, 520.0),
    ("2024-06-18", 107.0, 170.0),
    ("2024-06-19", 341.0, 290.0),
    ("2024-06-20", 408.0, 450.0),
    ("2024-06-21", 169.0, 210.0),
    ("2024-06-22", 317.0, 270.0),
    ("2024-06-23", 480.0, 530.0),
    ("2024-06-24", 132.0, 180.0),
    ("2024-06-25", 141.0, 190.0),
    ("2024-06-26", 434.0, 380.0),
    ("2024-06-27", 448.0, 490.0),
    ("2024-06-28", 149.0, 200.0),
    ("2024-06-29", 103.0, 160.0),
    ("2024-06-30", 446.0, 400.0),
];

fn format_short_date(iso: &str) -> String {
    let mut parts = iso.split('-');
    let _year = parts.next();
    let month = match parts.next().unwrap_or("") {
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        other => other,
    };
    let day = parts
        .next()
        .and_then(|d| d.parse::<u32>().ok())
        .map_or_else(String::new, |d| d.to_string());
    format!("{month} {day}")
}

#[component]
pub fn ChartAreaInteractive() -> Element {
    let mut time_range = use_signal(|| "90d".to_owned());
    let range_val = time_range.read().clone();

    let min_date = match range_val.as_str() {
        "30d" => "2024-05-31",
        "7d" => "2024-06-23",
        _ => "2024-04-01",
    };

    let config = Chart::Config::new()
        .with_label("visitors", "Visitors")
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let data: Vec<Chart::Datum> = RAW_DATA
        .iter()
        .filter(|(date, _, _)| *date >= min_date)
        .map(|(date, desktop, mobile)| {
            Chart::Datum::new(format_short_date(date))
                .with_value("mobile", *mobile)
                .with_value("desktop", *desktop)
        })
        .collect();

    rsx! {
        Card::Root { class: "pt-0",
            Card::Header { class: "flex items-center gap-2 space-y-0 border-b pt-5 pb-6 sm:flex-row",
                div { class: "grid flex-1 gap-1",
                    Card::Title { "Area Chart - Interactive" }
                    Card::Description { "Showing total visitors for the last 3 months" }
                }
                Select::Root {
                    value: range_val,
                    items: Some(vec![
                        SelectItemData::new("90d", "Last 3 months", false),
                        SelectItemData::new("30d", "Last 30 days", false),
                        SelectItemData::new("7d", "Last 7 days", false),
                    ]),
                    on_value_change: move |next: Option<String>| {
                        if let Some(val) = next {
                            time_range.set(val);
                        }
                    },
                    Select::Trigger {
                        class: "hidden w-[160px] rounded-lg sm:ml-auto sm:flex",
                        "aria-label": "Select a value",
                        Select::Value { placeholder: "Last 3 months" }
                    }
                    Select::Content { class: "rounded-xl",
                        Select::Group {
                            Select::Item { value: "90d", text: "Last 3 months", class: "rounded-lg", "Last 3 months" }
                            Select::Item { value: "30d", text: "Last 30 days", class: "rounded-lg", "Last 30 days" }
                            Select::Item { value: "7d", text: "Last 7 days", class: "rounded-lg", "Last 7 days" }
                        }
                    }
                }
            }
            Card::Content { class: "px-2 pt-4 sm:px-6 sm:pt-6",
                Chart::Container {
                    id: "area-interactive",
                    config: config,
                    data: data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    AreaChart {
                        data: data,
                        series: vec!["mobile".to_owned(), "desktop".to_owned()],
                        stacked: true,
                        curve: Some(CurveKind::Natural),
                        gradient: true,
                        gradient_fill_opacity: Some(0.6),
                        top_opacity: Some(0.8),
                        bottom_opacity: Some(0.1),
                        show_grid: true,
                        show_x_axis: true,
                        x_tick_preserve_end: true,
                        show_y_axis: false,
                        min_tick_gap: 32.0,
                        show_cursor: false,
                    }
                    Chart::Tooltip {
                        cursor: false,
                        Chart::TooltipContent {
                            indicator: Chart::TooltipIndicator::Dot,
                        }
                    }
                    Chart::Legend {
                        Chart::LegendContent {}
                    }
                }
            }
        }
    }
}
