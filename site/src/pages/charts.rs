use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy};
use shadcn_dioxus::{
    AreaChart, Badge, BadgeVariant, BarChart, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardDescription, CardFooter, CardHeader, CardTitle, ChartConfig, ChartContainer, ChartDatum,
    ChartLegend, ChartLegendAlign, ChartTooltip, ChartTooltipContent, ChartTooltipIndicator,
    LineChart, PieChart, RadarChart, RadialChart,
};

use crate::components::PageHead;
use crate::design_system::copy_text_to_clipboard;
use crate::routes::Route;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChartCategoryMeta {
    slug: &'static str,
    label: &'static str,
    title: &'static str,
    description: &'static str,
}

const CHART_CATEGORIES: &[ChartCategoryMeta] = &[
    ChartCategoryMeta {
        slug: "area",
        label: "Area Charts",
        title: "Area Charts",
        description: "Stacked, linear, and multi-series SVG area charts with interactive tooltips.",
    },
    ChartCategoryMeta {
        slug: "bar",
        label: "Bar Charts",
        title: "Bar Charts",
        description: "Grouped, stacked, and single-series vertical bar charts rendered in pure Rust.",
    },
    ChartCategoryMeta {
        slug: "line",
        label: "Line Charts",
        title: "Line Charts",
        description: "Smooth Bezier, linear polyline, and minimal trend line charts.",
    },
    ChartCategoryMeta {
        slug: "pie",
        label: "Pie Charts",
        title: "Pie Charts",
        description: "Classic pie, donut, and thin-ring charts with centroid hit targets.",
    },
    ChartCategoryMeta {
        slug: "radar",
        label: "Radar Charts",
        title: "Radar Charts",
        description: "Concentric polar grid radar charts comparing multi-dimensional metrics.",
    },
    ChartCategoryMeta {
        slug: "radial",
        label: "Radial Charts",
        title: "Radial Charts",
        description: "Concentric radial bars and gauge arcs with customizable sweep angles.",
    },
    ChartCategoryMeta {
        slug: "tooltip",
        label: "Tooltips",
        title: "Chart Tooltips",
        description: "Dot, line, and dashed tooltip indicators with formatted tabular values.",
    },
];

fn find_chart_category(slug: &str) -> &'static ChartCategoryMeta {
    CHART_CATEGORIES
        .iter()
        .find(|c| c.slug == slug)
        .unwrap_or(&CHART_CATEGORIES[0])
}

fn monthly_traffic_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)")
}

fn monthly_traffic_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Jan").with_value("desktop", 186.0).with_value("mobile", 80.0),
        ChartDatum::new("Feb").with_value("desktop", 305.0).with_value("mobile", 200.0),
        ChartDatum::new("Mar").with_value("desktop", 237.0).with_value("mobile", 120.0),
        ChartDatum::new("Apr").with_value("desktop", 173.0).with_value("mobile", 190.0),
        ChartDatum::new("May").with_value("desktop", 209.0).with_value("mobile", 130.0),
        ChartDatum::new("Jun").with_value("desktop", 214.0).with_value("mobile", 140.0),
    ]
}

fn revenue_channels_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("direct", "Direct", "var(--chart-1)")
        .with_series("organic", "Organic", "var(--chart-3)")
        .with_series("referral", "Referral", "var(--chart-4)")
}

fn revenue_channels_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Q1")
            .with_value("direct", 420.0)
            .with_value("organic", 310.0)
            .with_value("referral", 140.0),
        ChartDatum::new("Q2")
            .with_value("direct", 510.0)
            .with_value("organic", 390.0)
            .with_value("referral", 185.0),
        ChartDatum::new("Q3")
            .with_value("direct", 470.0)
            .with_value("organic", 440.0)
            .with_value("referral", 215.0),
        ChartDatum::new("Q4")
            .with_value("direct", 615.0)
            .with_value("organic", 520.0)
            .with_value("referral", 260.0),
    ]
}

fn single_series_config() -> ChartConfig {
    ChartConfig::new().with_series("deployments", "Deployments", "var(--chart-2)")
}

fn single_series_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Mon").with_value("deployments", 48.0),
        ChartDatum::new("Tue").with_value("deployments", 74.0),
        ChartDatum::new("Wed").with_value("deployments", 62.0),
        ChartDatum::new("Thu").with_value("deployments", 91.0),
        ChartDatum::new("Fri").with_value("deployments", 85.0),
        ChartDatum::new("Sat").with_value("deployments", 34.0),
    ]
}

fn browser_share_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)")
        .with_series("other", "Other", "var(--chart-5)")
}

fn browser_share_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Chrome").with_value("chrome", 275.0),
        ChartDatum::new("Safari").with_value("safari", 200.0),
        ChartDatum::new("Firefox").with_value("firefox", 187.0),
        ChartDatum::new("Edge").with_value("edge", 173.0),
        ChartDatum::new("Other").with_value("other", 90.0),
    ]
}

fn device_mix_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("web", "Web", "var(--chart-1)")
        .with_series("native", "Blitz Native", "var(--chart-2)")
        .with_series("mobile", "Mobile", "var(--chart-3)")
}

fn device_mix_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Web").with_value("web", 540.0),
        ChartDatum::new("Blitz Native").with_value("native", 310.0),
        ChartDatum::new("Mobile").with_value("mobile", 215.0),
    ]
}

fn radar_scores_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Speed").with_value("desktop", 92.0).with_value("mobile", 78.0),
        ChartDatum::new("A11y").with_value("desktop", 98.0).with_value("mobile", 94.0),
        ChartDatum::new("SEO").with_value("desktop", 95.0).with_value("mobile", 91.0),
        ChartDatum::new("Bundle").with_value("desktop", 84.0).with_value("mobile", 88.0),
        ChartDatum::new("SSR").with_value("desktop", 96.0).with_value("mobile", 90.0),
        ChartDatum::new("DX").with_value("desktop", 91.0).with_value("mobile", 85.0),
    ]
}

/// Default `/charts` route rendering the `"area"` chart category.
#[component]
pub fn ChartsIndex() -> Element {
    rsx! {
        ChartsCategory { chart_type: "area".to_string() }
    }
}

/// Interactive chart gallery route at `/charts/:chart_type`.
#[component]
pub fn ChartsCategory(chart_type: String) -> Element {
    let mut copied_cli = use_signal(|| false);
    let meta = find_chart_category(&chart_type);
    let cli_command = "shadcn-dioxus add chart";
    let canonical = if chart_type == "area" {
        "/charts".to_string()
    } else {
        format!("/charts/{}", meta.slug)
    };

    rsx! {
        PageHead {
            title: format!("{} — shadcn-dioxus", meta.title),
            description: meta.description.to_string(),
            canonical_path: Some(canonical),
        }
        div {
            class: "container-wrapper py-8",
            div {
                class: "container",
                div {
                    class: "min-w-0 space-y-6",

            // Page header with Copy CLI button
            header {
                class: "flex flex-col gap-4 border-b border-border pb-6 sm:flex-row sm:items-end sm:justify-between",
                div {
                    class: "space-y-2",
                    div {
                        class: "flex items-center gap-2",
                        h1 {
                            class: "text-3xl font-semibold tracking-tight text-foreground sm:text-4xl",
                            "Charts"
                        }
                        Badge { variant: BadgeVariant::Secondary, "Pure-Rust SVG" }
                    }
                    p {
                        class: "max-w-2xl text-sm leading-6 text-muted-foreground sm:text-base",
                        "Dual-host SVG charts backed by ChartContainer, ChartTooltip, and ChartLegend. Theme-aware via OKLCH --chart-1..5 tokens."
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: move |_| {
                        copy_text_to_clipboard(cli_command);
                        copied_cli.set(true);
                    },
                    if copied_cli() {
                        Check { class: "mr-1.5 size-3.5", "aria-hidden": "true" }
                        "Copied: {cli_command}"
                    } else {
                        Copy { class: "mr-1.5 size-3.5", "aria-hidden": "true" }
                        "{cli_command}"
                    }
                }
            }

            // 7 category tabs
            nav {
                aria_label: "Chart categories",
                class: "flex items-center gap-1 overflow-x-auto pb-1",
                for cat in CHART_CATEGORIES {
                    {
                        let is_active = cat.slug == meta.slug;
                        let link_class = if is_active {
                            "inline-flex shrink-0 items-center rounded-full bg-muted px-3.5 py-1.5 text-sm font-medium text-foreground transition-colors"
                        } else {
                            "inline-flex shrink-0 items-center rounded-full px-3.5 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                        };
                        rsx! {
                            Link {
                                key: "{cat.slug}",
                                to: Route::ChartsCategory { chart_type: cat.slug.to_string() },
                                class: "{link_class}",
                                "data-active": if is_active { "true" } else { "false" },
                                "{cat.label}"
                            }
                        }
                    }
                }
            }

            // 3 interactive chart cards per category
            div {
                class: "grid gap-6 lg:grid-cols-3",
                "data-chart-category": "{meta.slug}",
                match meta.slug {
                    "bar" => render_bar_cards(),
                    "line" => render_line_cards(),
                    "pie" => render_pie_cards(),
                    "radar" => render_radar_cards(),
                    "radial" => render_radial_cards(),
                    "tooltip" => render_tooltip_cards(),
                    _ => render_area_cards(),
                }
            }
            {()}
                }
            }
        }
    }
}

fn render_area_cards() -> Element {
    let traffic_cfg = monthly_traffic_config();
    let traffic_data = monthly_traffic_data();
    let channels_cfg = revenue_channels_config();
    let channels_data = revenue_channels_data();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Area Chart — Stacked" }
                CardDescription { "Cumulative desktop and mobile visitors (Jan – Jun)." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-area-stacked",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    AreaChart { data: traffic_data.clone(), stacked: true, smooth: true }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Trending up by 5.2% this quarter." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Area Chart — Linear" }
                CardDescription { "Straight polyline segments without Bezier smoothing." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-area-linear",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    AreaChart { data: traffic_data.clone(), stacked: false, smooth: false, fill_opacity: 0.3 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Hover or Tab across months to inspect values." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Area Chart — Multi-Channel" }
                CardDescription { "Three acquisition channels overlaid across Q1 – Q4." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-area-channels",
                    config: channels_cfg,
                    data: channels_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    AreaChart { data: channels_data, stacked: false, smooth: true, fill_opacity: 0.2 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Click legend items to isolate a single series." }
            }
        }
    }
}

fn render_bar_cards() -> Element {
    let traffic_cfg = monthly_traffic_config();
    let traffic_data = monthly_traffic_data();
    let single_cfg = single_series_config();
    let single_data = single_series_data();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Bar Chart — Grouped" }
                CardDescription { "Side-by-side desktop and mobile sessions." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-bar-grouped",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    BarChart { data: traffic_data.clone(), stacked: false, bar_radius: 4.0 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Grouped columns with rounded corners." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Bar Chart — Stacked" }
                CardDescription { "Combined monthly totals stacked per category." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-bar-stacked",
                    config: traffic_cfg,
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    BarChart { data: traffic_data, stacked: true, bar_radius: 3.0 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Stacks cleanly on shared Y-axis scale." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Bar Chart — Daily Cadence" }
                CardDescription { "Single-series weekly deployment count." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-bar-single",
                    config: single_cfg,
                    data: single_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    BarChart { data: single_data, stacked: false, bar_radius: 6.0 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "394 total deployments across the week." }
            }
        }
    }
}

fn render_line_cards() -> Element {
    let traffic_cfg = monthly_traffic_config();
    let traffic_data = monthly_traffic_data();
    let channels_cfg = revenue_channels_config();
    let channels_data = revenue_channels_data();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Line Chart — Smooth Dots" }
                CardDescription { "Cubic Bezier trend lines with interactive vertex markers." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-line-smooth",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    LineChart { data: traffic_data.clone(), smooth: true, show_dots: true }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Active vertex enlarges on hover or keyboard focus." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Line Chart — Linear" }
                CardDescription { "Crisp point-to-point segments for exact rate inspection." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-line-linear",
                    config: traffic_cfg,
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    LineChart { data: traffic_data, smooth: false, show_dots: true, stroke_width: 2.5 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Zero interpolation overshoot between data points." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Line Chart — Minimal" }
                CardDescription { "Dotless multi-channel curves with bold 3px stroke." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-line-minimal",
                    config: channels_cfg,
                    data: channels_data.clone(),
                    class: "aspect-auto h-[240px] w-full",
                    LineChart { data: channels_data, smooth: true, show_dots: false, stroke_width: 3.0 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Clean executive summary presentation." }
            }
        }
    }
}

fn render_pie_cards() -> Element {
    let browser_cfg = browser_share_config();
    let browser_data = browser_share_data();
    let device_cfg = device_mix_config();
    let device_data = device_mix_data();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Pie Chart — Classic" }
                CardDescription { "Browser distribution with inline percentage labels." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-pie-classic",
                    config: browser_cfg.clone(),
                    data: browser_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    PieChart { data: browser_data.clone(), inner_radius: 0.0, outer_radius: 96.0, show_labels: true }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "925 sampled browser sessions." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Pie Chart — Donut" }
                CardDescription { "Hollow center ring highlighting proportional share." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-pie-donut",
                    config: browser_cfg,
                    data: browser_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    PieChart { data: browser_data, inner_radius: 50.0, outer_radius: 96.0, show_labels: true }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Centroid hit buttons enable keyboard inspection." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Pie Chart — Thin Ring" }
                CardDescription { "Runtime target breakdown across Web, Blitz, and Mobile." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-pie-ring",
                    config: device_cfg,
                    data: device_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    PieChart { data: device_data, inner_radius: 68.0, outer_radius: 98.0, show_labels: false }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Labels hidden for uncluttered thin arcs." }
            }
        }
    }
}

fn render_radar_cards() -> Element {
    let traffic_cfg = monthly_traffic_config();
    let scores_data = radar_scores_data();
    let traffic_data = monthly_traffic_data();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Radar Chart — Benchmarks" }
                CardDescription { "Desktop vs. mobile quality profile across 6 axes." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-radar-benchmarks",
                    config: traffic_cfg.clone(),
                    data: scores_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    RadarChart { data: scores_data.clone(), grid_levels: 4, show_grid: true, show_labels: true, fill_opacity: 0.25 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Six-axis comparison with concentric grid rings." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Radar Chart — Dense Grid" }
                CardDescription { "6 concentric levels with richer 0.35 polygon fill." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-radar-dense",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    RadarChart { data: traffic_data, grid_levels: 6, show_grid: true, show_labels: true, fill_opacity: 0.35 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Monthly seasonal shape across Jan – Jun." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Radar Chart — Crisp Outline" }
                CardDescription { "Low fill opacity emphasizing polygon perimeter contrast." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-radar-outline",
                    config: traffic_cfg,
                    data: scores_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    RadarChart { data: scores_data, grid_levels: 3, show_grid: true, show_labels: true, fill_opacity: 0.1 }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Ideal for overlapping multi-series comparisons." }
            }
        }
    }
}

fn render_radial_cards() -> Element {
    let browser_cfg = browser_share_config();
    let browser_data = browser_share_data();
    let device_cfg = device_mix_config();
    let device_data = device_mix_data();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Radial Chart — Full Circle" }
                CardDescription { "Concentric 360° rings with muted background tracks." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-radial-full",
                    config: browser_cfg.clone(),
                    data: browser_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    RadialChart {
                        data: browser_data.clone(),
                        inner_radius: 36.0,
                        outer_radius: 102.0,
                        start_angle: 0.0,
                        end_angle: 360.0,
                        show_track: true,
                    }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Scaled relative to peak ring value." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Radial Chart — Gauge Sweep" }
                CardDescription { "240° speedometer arc from -120° to +120°." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-radial-gauge",
                    config: device_cfg.clone(),
                    data: device_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    RadialChart {
                        data: device_data.clone(),
                        inner_radius: 44.0,
                        outer_radius: 102.0,
                        start_angle: -120.0,
                        end_angle: 120.0,
                        show_track: true,
                    }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Rounded stroke caps across all concentric arcs." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Radial Chart — Open Arcs" }
                CardDescription { "Three-quarter sweep with background tracks disabled." }
            }
            CardContent {
                ChartContainer {
                    id: "gallery-radial-open",
                    config: device_cfg,
                    data: device_data.clone(),
                    class: "aspect-auto h-[250px] w-full",
                    RadialChart {
                        data: device_data,
                        inner_radius: 40.0,
                        outer_radius: 102.0,
                        start_angle: 0.0,
                        end_angle: 270.0,
                        show_track: false,
                    }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    ChartLegend { align: ChartLegendAlign::Bottom }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Minimalist open radial silhouette." }
            }
        }
    }
}

fn render_tooltip_cards() -> Element {
    let traffic_cfg = monthly_traffic_config();
    let traffic_data = monthly_traffic_data();
    let sample_datum = traffic_data[1].clone();

    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Tooltip — Dot Indicator" }
                CardDescription { "Default rounded square swatch next to each series." }
            }
            CardContent {
                class: "space-y-3",
                ChartContainer {
                    id: "gallery-tooltip-dot",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[210px] w-full",
                    BarChart { data: traffic_data.clone(), stacked: false }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dot }
                    div {
                        class: "mt-2 flex justify-center",
                        ChartTooltipContent {
                            active: true,
                            datum: Some(sample_datum.clone()),
                            indicator: ChartTooltipIndicator::Dot,
                        }
                    }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "Hover bars for live floating ChartTooltip." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Tooltip — Line Indicator" }
                CardDescription { "Vertical solid bar indicator stretching the row height." }
            }
            CardContent {
                class: "space-y-3",
                ChartContainer {
                    id: "gallery-tooltip-line",
                    config: traffic_cfg.clone(),
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[210px] w-full",
                    AreaChart { data: traffic_data.clone(), stacked: true, smooth: true }
                    ChartTooltip { indicator: ChartTooltipIndicator::Line }
                    div {
                        class: "mt-2 flex justify-center",
                        ChartTooltipContent {
                            active: true,
                            datum: Some(sample_datum.clone()),
                            indicator: ChartTooltipIndicator::Line,
                        }
                    }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "ChartTooltipIndicator::Line preset." }
            }
        }

        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Tooltip — Dashed Indicator" }
                CardDescription { "Dashed border indicator suited for forecast series." }
            }
            CardContent {
                class: "space-y-3",
                ChartContainer {
                    id: "gallery-tooltip-dashed",
                    config: traffic_cfg,
                    data: traffic_data.clone(),
                    class: "aspect-auto h-[210px] w-full",
                    LineChart { data: traffic_data, smooth: true, show_dots: true }
                    ChartTooltip { indicator: ChartTooltipIndicator::Dashed }
                    div {
                        class: "mt-2 flex justify-center",
                        ChartTooltipContent {
                            active: true,
                            datum: Some(sample_datum),
                            indicator: ChartTooltipIndicator::Dashed,
                        }
                    }
                }
            }
            CardFooter {
                p { class: "text-xs text-muted-foreground", "ChartTooltipIndicator::Dashed preset." }
            }
        }
    }
}
