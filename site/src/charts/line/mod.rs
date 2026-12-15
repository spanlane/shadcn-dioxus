use dioxus::prelude::*;

pub mod chart_line_default;
pub mod chart_line_dots;
pub mod chart_line_dots_colors;
pub mod chart_line_dots_custom;
pub mod chart_line_interactive;
pub mod chart_line_label;
pub mod chart_line_label_custom;
pub mod chart_line_linear;
pub mod chart_line_multiple;
pub mod chart_line_step;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-line-interactive" => Some(rsx! { chart_line_interactive::ChartLineInteractive {} }),
        "chart-line-default" => Some(rsx! { chart_line_default::ChartLineDefault {} }),
        "chart-line-linear" => Some(rsx! { chart_line_linear::ChartLineLinear {} }),
        "chart-line-step" => Some(rsx! { chart_line_step::ChartLineStep {} }),
        "chart-line-multiple" => Some(rsx! { chart_line_multiple::ChartLineMultiple {} }),
        "chart-line-dots" => Some(rsx! { chart_line_dots::ChartLineDots {} }),
        "chart-line-dots-custom" => Some(rsx! { chart_line_dots_custom::ChartLineDotsCustom {} }),
        "chart-line-dots-colors" => Some(rsx! { chart_line_dots_colors::ChartLineDotsColors {} }),
        "chart-line-label" => Some(rsx! { chart_line_label::ChartLineLabel {} }),
        "chart-line-label-custom" => Some(rsx! { chart_line_label_custom::ChartLineLabelCustom {} }),
        _ => None,
    }
}
