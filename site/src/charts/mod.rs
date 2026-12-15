use dioxus::prelude::*;

pub mod area;
pub mod bar;
pub mod line;
pub mod pie;
pub mod radar;
pub mod radial;
pub mod tooltip;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartMeta {
    pub id: &'static str,
    pub category: &'static str,
    pub full_width: bool,
}

const AREA_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-area-interactive", category: "area", full_width: true },
    ChartMeta { id: "chart-area-default", category: "area", full_width: false },
    ChartMeta { id: "chart-area-linear", category: "area", full_width: false },
    ChartMeta { id: "chart-area-step", category: "area", full_width: false },
    ChartMeta { id: "chart-area-legend", category: "area", full_width: false },
    ChartMeta { id: "chart-area-stacked", category: "area", full_width: false },
    ChartMeta { id: "chart-area-stacked-expand", category: "area", full_width: false },
    ChartMeta { id: "chart-area-icons", category: "area", full_width: false },
    ChartMeta { id: "chart-area-gradient", category: "area", full_width: false },
    ChartMeta { id: "chart-area-axes", category: "area", full_width: false },
];

const BAR_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-bar-interactive", category: "bar", full_width: true },
    ChartMeta { id: "chart-bar-default", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-horizontal", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-multiple", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-stacked", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-label", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-label-custom", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-mixed", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-active", category: "bar", full_width: false },
    ChartMeta { id: "chart-bar-negative", category: "bar", full_width: false },
];

const LINE_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-line-interactive", category: "line", full_width: true },
    ChartMeta { id: "chart-line-default", category: "line", full_width: false },
    ChartMeta { id: "chart-line-linear", category: "line", full_width: false },
    ChartMeta { id: "chart-line-step", category: "line", full_width: false },
    ChartMeta { id: "chart-line-multiple", category: "line", full_width: false },
    ChartMeta { id: "chart-line-dots", category: "line", full_width: false },
    ChartMeta { id: "chart-line-dots-custom", category: "line", full_width: false },
    ChartMeta { id: "chart-line-dots-colors", category: "line", full_width: false },
    ChartMeta { id: "chart-line-label", category: "line", full_width: false },
    ChartMeta { id: "chart-line-label-custom", category: "line", full_width: false },
];

const PIE_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-pie-simple", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-separator-none", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-label", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-label-custom", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-label-list", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-legend", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-donut", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-donut-active", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-donut-text", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-stacked", category: "pie", full_width: false },
    ChartMeta { id: "chart-pie-interactive", category: "pie", full_width: false },
];

const RADAR_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-radar-default", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-dots", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-lines-only", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-label-custom", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-grid-custom", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-grid-none", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-grid-circle", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-grid-circle-no-lines", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-grid-circle-fill", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-grid-fill", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-multiple", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-legend", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-icons", category: "radar", full_width: false },
    ChartMeta { id: "chart-radar-radius", category: "radar", full_width: false },
];

const RADIAL_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-radial-simple", category: "radial", full_width: false },
    ChartMeta { id: "chart-radial-label", category: "radial", full_width: false },
    ChartMeta { id: "chart-radial-grid", category: "radial", full_width: false },
    ChartMeta { id: "chart-radial-text", category: "radial", full_width: false },
    ChartMeta { id: "chart-radial-shape", category: "radial", full_width: false },
    ChartMeta { id: "chart-radial-stacked", category: "radial", full_width: false },
];

const TOOLTIP_CHARTS: &[ChartMeta] = &[
    ChartMeta { id: "chart-tooltip-default", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-indicator-line", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-indicator-none", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-label-custom", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-label-formatter", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-label-none", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-formatter", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-icons", category: "tooltip", full_width: false },
    ChartMeta { id: "chart-tooltip-advanced", category: "tooltip", full_width: false },
];

pub fn charts_for_category(category: &str) -> &'static [ChartMeta] {
    match category {
        "area" => AREA_CHARTS,
        "bar" => BAR_CHARTS,
        "line" => LINE_CHARTS,
        "pie" => PIE_CHARTS,
        "radar" => RADAR_CHARTS,
        "radial" => RADIAL_CHARTS,
        "tooltip" => TOOLTIP_CHARTS,
        _ => &[],
    }
}

pub fn render_chart(id: &str) -> Element {
    area::render(id)
        .or_else(|| bar::render(id))
        .or_else(|| line::render(id))
        .or_else(|| pie::render(id))
        .or_else(|| radar::render(id))
        .or_else(|| radial::render(id))
        .or_else(|| tooltip::render(id))
        .unwrap_or_else(|| rsx! {})
}
