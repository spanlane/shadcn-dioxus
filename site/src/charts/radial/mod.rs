use dioxus::prelude::*;

pub mod chart_radial_grid;
pub mod chart_radial_label;
pub mod chart_radial_shape;
pub mod chart_radial_simple;
pub mod chart_radial_stacked;
pub mod chart_radial_text;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-radial-simple" => Some(rsx! { chart_radial_simple::ChartRadialSimple {} }),
        "chart-radial-label" => Some(rsx! { chart_radial_label::ChartRadialLabel {} }),
        "chart-radial-grid" => Some(rsx! { chart_radial_grid::ChartRadialGrid {} }),
        "chart-radial-text" => Some(rsx! { chart_radial_text::ChartRadialText {} }),
        "chart-radial-shape" => Some(rsx! { chart_radial_shape::ChartRadialShape {} }),
        "chart-radial-stacked" => Some(rsx! { chart_radial_stacked::ChartRadialStacked {} }),
        _ => None,
    }
}
