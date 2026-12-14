use dioxus::prelude::*;
use shadcn_dioxus::{
    BarChart, Card, CardContent, CardDescription, CardHeader, CardTitle, ChartConfig,
    ChartContainer, ChartDatum, ChartTooltip, ChartTooltipContent, format_chart_number,
};

const RAW_DATA: &[(&str, f64, f64)] = &[
    ("Apr 1", 222.0, 150.0),
    ("Apr 2", 97.0, 180.0),
    ("Apr 3", 167.0, 120.0),
    ("Apr 4", 242.0, 260.0),
    ("Apr 5", 373.0, 290.0),
    ("Apr 6", 301.0, 340.0),
    ("Apr 7", 245.0, 180.0),
    ("Apr 8", 409.0, 320.0),
    ("Apr 9", 59.0, 110.0),
    ("Apr 10", 261.0, 190.0),
    ("Apr 11", 327.0, 350.0),
    ("Apr 12", 292.0, 210.0),
    ("Apr 13", 342.0, 380.0),
    ("Apr 14", 137.0, 220.0),
    ("Apr 15", 120.0, 170.0),
    ("Apr 16", 138.0, 190.0),
    ("Apr 17", 446.0, 360.0),
    ("Apr 18", 364.0, 410.0),
    ("Apr 19", 243.0, 180.0),
    ("Apr 20", 89.0, 150.0),
    ("Apr 21", 137.0, 200.0),
    ("Apr 22", 224.0, 170.0),
    ("Apr 23", 138.0, 230.0),
    ("Apr 24", 387.0, 290.0),
    ("Apr 25", 215.0, 250.0),
    ("Apr 26", 75.0, 130.0),
    ("Apr 27", 383.0, 420.0),
    ("Apr 28", 122.0, 180.0),
    ("Apr 29", 315.0, 240.0),
    ("Apr 30", 454.0, 380.0),
];

#[component]
pub fn ChartDemo() -> Element {
    let mut active_chart = use_signal(|| "desktop");
    let active_key = *active_chart.read();

    let desktop_total: f64 = RAW_DATA.iter().map(|(_, d, _)| *d).sum();
    let mobile_total: f64 = RAW_DATA.iter().map(|(_, _, m)| *m).sum();

    let config = ChartConfig::new()
        .with_series("views", "Page Views", "var(--chart-1)")
        .with_series("desktop", "Desktop", "var(--chart-2)")
        .with_series("mobile", "Mobile", "var(--chart-1)");

    let data: Vec<ChartDatum> = RAW_DATA
        .iter()
        .map(|(date, desktop, mobile)| {
            let value = if active_key == "desktop" {
                *desktop
            } else {
                *mobile
            };
            ChartDatum::new(*date).with_value(active_key, value)
        })
        .collect();

    let kpis = [
        ("desktop", "Desktop", desktop_total),
        ("mobile", "Mobile", mobile_total),
    ];

    rsx! {
        Card { class: "w-full py-0 pb-4",
            CardHeader { class: "flex flex-col items-stretch border-b p-0! sm:flex-row",
                div { class: "flex flex-1 flex-col justify-center gap-1 px-6 pt-4 pb-3 sm:py-0!",
                    CardTitle { "Bar Chart - Interactive" }
                    CardDescription { "Showing total visitors for the last 3 months" }
                }
                div { class: "flex",
                    for (key, label, total) in kpis {
                        button {
                            key: "{key}",
                            r#type: "button",
                            "data-active": if active_key == key { "true" } else { "false" },
                            class: "relative z-30 flex flex-1 flex-col justify-center gap-1 border-t px-6 py-4 text-left even:border-l data-[active=true]:bg-muted/50 sm:border-t-0 sm:border-l sm:px-8 sm:py-6",
                            onclick: move |_| active_chart.set(key),
                            span { class: "text-xs text-muted-foreground", "{label}" }
                            span { class: "text-lg leading-none font-bold sm:text-3xl",
                                "{format_chart_number(total)}"
                            }
                        }
                    }
                }
            }
            CardContent { class: "px-2 sm:p-6",
                ChartContainer {
                    id: "bar-interactive",
                    config: config,
                    data: data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    BarChart {
                        data: data,
                        series: vec![active_key.to_owned()],
                        show_grid: true,
                        show_x_axis: true,
                        show_y_axis: false,
                        min_tick_gap: 32.0,
                        bar_radius: 0.0,
                        show_cursor: true,
                    }
                    ChartTooltip {
                        ChartTooltipContent {
                            class: "w-[150px]",
                            name_key: "views",
                            label_formatter: Callback::new(|(label, _): (String, ChartDatum)| {
                                format!("{label}, 2024")
                            }),
                        }
                    }
                }
            }
        }
    }
}
