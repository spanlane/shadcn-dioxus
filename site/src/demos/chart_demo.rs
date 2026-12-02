use dioxus::prelude::*;
use shadcn_dioxus::{
    AreaChart, BarChart, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardHeader, CardTitle, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendAlign,
    ChartLegendContent, ChartTooltip, ChartTooltipContent, ChartTooltipIndicator, LineChart,
    PieChart, RadarChart, RadialChart,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChartKind {
    Bar,
    Line,
    Area,
    Pie,
    Radar,
    Radial,
}

impl ChartKind {
    const ALL: [Self; 6] = [
        Self::Bar,
        Self::Line,
        Self::Area,
        Self::Pie,
        Self::Radar,
        Self::Radial,
    ];

    const fn id(self) -> &'static str {
        match self {
            Self::Bar => "demo-bar",
            Self::Line => "demo-line",
            Self::Area => "demo-area",
            Self::Pie => "demo-pie",
            Self::Radar => "demo-radar",
            Self::Radial => "demo-radial",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Bar => "Bar",
            Self::Line => "Line",
            Self::Area => "Area",
            Self::Pie => "Pie / Donut",
            Self::Radar => "Radar",
            Self::Radial => "Radial",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Bar => "Monthly desktop and mobile traffic rendered as pure-Rust SVG bars.",
            Self::Line => "Smooth cubic Bezier trend lines with interactive vertex hover targets.",
            Self::Area => "Shaded multi-series area plot with grouped or stacked baseline modes.",
            Self::Pie => "Donut share breakdown across primary desktop browsers.",
            Self::Radar => "Concentric polar polygon grid comparing monthly platform traffic.",
            Self::Radial => "Concentric radial progress arcs with muted background tracks.",
        }
    }

    const fn supports_stacked(self) -> bool {
        matches!(self, Self::Bar | Self::Area)
    }
}

fn monthly_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)")
}

fn monthly_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("Mar")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
        ChartDatum::new("Apr")
            .with_value("desktop", 173.0)
            .with_value("mobile", 190.0),
        ChartDatum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0),
        ChartDatum::new("Jun")
            .with_value("desktop", 214.0)
            .with_value("mobile", 140.0),
    ]
}

fn browser_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
}

fn browser_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Chrome").with_value("chrome", 275.0),
        ChartDatum::new("Safari").with_value("safari", 200.0),
        ChartDatum::new("Firefox").with_value("firefox", 187.0),
        ChartDatum::new("Edge").with_value("edge", 173.0),
    ]
}

#[component]
pub fn ChartDemo() -> Element {
    let mut active_chart = use_signal(|| ChartKind::Bar);
    let mut stacked = use_signal(|| false);

    let current = active_chart();
    let is_stacked = stacked();

    let (config, data) = match current {
        ChartKind::Bar | ChartKind::Line | ChartKind::Area | ChartKind::Radar => {
            (monthly_config(), monthly_data())
        }
        ChartKind::Pie | ChartKind::Radial => (browser_config(), browser_data()),
    };

    let indicator = match current {
        ChartKind::Line => ChartTooltipIndicator::Line,
        ChartKind::Area => ChartTooltipIndicator::Dashed,
        _ => ChartTooltipIndicator::Dot,
    };

    rsx! {
        Card {
            class: "w-full max-w-2xl",
            CardHeader {
                has_description: true,
                CardTitle { "Analytics Overview — {current.label()}" }
                CardDescription { "{current.description()}" }
                div {
                    class: "flex flex-wrap items-center gap-1.5 pt-2",
                    for kind in ChartKind::ALL {
                        Button {
                            key: "{kind.id()}",
                            variant: if current == kind {
                                ButtonVariant::Default
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ButtonSize::Sm,
                            on_press: move |_| active_chart.set(kind),
                            "{kind.label()}"
                        }
                    }
                    Button {
                        variant: if is_stacked && current.supports_stacked() {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                        size: ButtonSize::Sm,
                        disabled: !current.supports_stacked(),
                        on_press: move |_| stacked.set(!stacked()),
                        if is_stacked {
                            "Stacked: On"
                        } else {
                            "Stacked: Off"
                        }
                    }
                }
            }
            CardContent {
                ChartContainer {
                    key: "{current.id()}",
                    id: current.id(),
                    config: config,
                    data: data.clone(),
                    class: "min-h-[260px] w-full",
                    match current {
                        ChartKind::Bar => rsx! {
                            BarChart {
                                data: data.clone(),
                                stacked: is_stacked,
                            }
                        },
                        ChartKind::Line => rsx! {
                            LineChart {
                                data: data.clone(),
                                smooth: true,
                                show_dots: true,
                            }
                        },
                        ChartKind::Area => rsx! {
                            AreaChart {
                                data: data.clone(),
                                stacked: is_stacked,
                                smooth: true,
                            }
                        },
                        ChartKind::Pie => rsx! {
                            PieChart {
                                data: data.clone(),
                                inner_radius: 48.0,
                                outer_radius: 100.0,
                                show_labels: true,
                            }
                        },
                        ChartKind::Radar => rsx! {
                            RadarChart {
                                data: data.clone(),
                                grid_levels: 4,
                            }
                        },
                        ChartKind::Radial => rsx! {
                            RadialChart {
                                data: data.clone(),
                                inner_radius: 44.0,
                                outer_radius: 104.0,
                                show_track: true,
                            }
                        },
                    }
                    ChartTooltip {
                        indicator: indicator,
                        ChartTooltipContent {
                            indicator: indicator,
                        }
                    }
                    ChartLegend {
                        align: ChartLegendAlign::Bottom,
                        ChartLegendContent {
                            align: ChartLegendAlign::Bottom,
                        }
                    }
                }
            }
        }
    }
}
