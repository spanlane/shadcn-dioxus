use dioxus::prelude::*;

pub mod chart_area_axes;
pub mod chart_area_default;
pub mod chart_area_gradient;
pub mod chart_area_icons;
pub mod chart_area_interactive;
pub mod chart_area_legend;
pub mod chart_area_linear;
pub mod chart_area_stacked;
pub mod chart_area_stacked_expand;
pub mod chart_area_step;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-area-interactive" => Some(rsx! { chart_area_interactive::ChartAreaInteractive {} }),
        "chart-area-default" => Some(rsx! { chart_area_default::ChartAreaDefault {} }),
        "chart-area-linear" => Some(rsx! { chart_area_linear::ChartAreaLinear {} }),
        "chart-area-step" => Some(rsx! { chart_area_step::ChartAreaStep {} }),
        "chart-area-legend" => Some(rsx! { chart_area_legend::ChartAreaLegend {} }),
        "chart-area-stacked" => Some(rsx! { chart_area_stacked::ChartAreaStacked {} }),
        "chart-area-stacked-expand" => {
            Some(rsx! { chart_area_stacked_expand::ChartAreaStackedExpand {} })
        }
        "chart-area-icons" => Some(rsx! { chart_area_icons::ChartAreaIcons {} }),
        "chart-area-gradient" => Some(rsx! { chart_area_gradient::ChartAreaGradient {} }),
        "chart-area-axes" => Some(rsx! { chart_area_axes::ChartAreaAxes {} }),
        _ => None,
    }
}
