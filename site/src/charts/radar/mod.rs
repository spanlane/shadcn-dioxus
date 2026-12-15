use dioxus::prelude::*;

pub mod chart_radar_default;
pub mod chart_radar_dots;
pub mod chart_radar_grid_circle;
pub mod chart_radar_grid_circle_fill;
pub mod chart_radar_grid_circle_no_lines;
pub mod chart_radar_grid_custom;
pub mod chart_radar_grid_fill;
pub mod chart_radar_grid_none;
pub mod chart_radar_icons;
pub mod chart_radar_label_custom;
pub mod chart_radar_legend;
pub mod chart_radar_lines_only;
pub mod chart_radar_multiple;
pub mod chart_radar_radius;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-radar-default" => Some(rsx! { chart_radar_default::ChartRadarDefault {} }),
        "chart-radar-dots" => Some(rsx! { chart_radar_dots::ChartRadarDots {} }),
        "chart-radar-lines-only" => Some(rsx! { chart_radar_lines_only::ChartRadarLinesOnly {} }),
        "chart-radar-label-custom" => {
            Some(rsx! { chart_radar_label_custom::ChartRadarLabelCustom {} })
        }
        "chart-radar-grid-custom" => {
            Some(rsx! { chart_radar_grid_custom::ChartRadarGridCustom {} })
        }
        "chart-radar-grid-none" => Some(rsx! { chart_radar_grid_none::ChartRadarGridNone {} }),
        "chart-radar-grid-circle" => {
            Some(rsx! { chart_radar_grid_circle::ChartRadarGridCircle {} })
        }
        "chart-radar-grid-circle-no-lines" => Some(rsx! {
            chart_radar_grid_circle_no_lines::ChartRadarGridCircleNoLines {}
        }),
        "chart-radar-grid-circle-fill" => Some(rsx! {
            chart_radar_grid_circle_fill::ChartRadarGridCircleFill {}
        }),
        "chart-radar-grid-fill" => Some(rsx! { chart_radar_grid_fill::ChartRadarGridFill {} }),
        "chart-radar-multiple" => Some(rsx! { chart_radar_multiple::ChartRadarMultiple {} }),
        "chart-radar-legend" => Some(rsx! { chart_radar_legend::ChartRadarLegend {} }),
        "chart-radar-icons" => Some(rsx! { chart_radar_icons::ChartRadarIcons {} }),
        "chart-radar-radius" => Some(rsx! { chart_radar_radius::ChartRadarRadius {} }),
        _ => None,
    }
}
