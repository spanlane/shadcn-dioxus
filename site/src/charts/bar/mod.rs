use dioxus::prelude::*;

pub mod chart_bar_active;
pub mod chart_bar_default;
pub mod chart_bar_horizontal;
pub mod chart_bar_interactive;
pub mod chart_bar_label;
pub mod chart_bar_label_custom;
pub mod chart_bar_mixed;
pub mod chart_bar_multiple;
pub mod chart_bar_negative;
pub mod chart_bar_stacked;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-bar-interactive" => Some(rsx! { chart_bar_interactive::ChartBarInteractive {} }),
        "chart-bar-default" => Some(rsx! { chart_bar_default::ChartBarDefault {} }),
        "chart-bar-horizontal" => Some(rsx! { chart_bar_horizontal::ChartBarHorizontal {} }),
        "chart-bar-multiple" => Some(rsx! { chart_bar_multiple::ChartBarMultiple {} }),
        "chart-bar-stacked" => Some(rsx! { chart_bar_stacked::ChartBarStacked {} }),
        "chart-bar-label" => Some(rsx! { chart_bar_label::ChartBarLabel {} }),
        "chart-bar-label-custom" => Some(rsx! { chart_bar_label_custom::ChartBarLabelCustom {} }),
        "chart-bar-mixed" => Some(rsx! { chart_bar_mixed::ChartBarMixed {} }),
        "chart-bar-active" => Some(rsx! { chart_bar_active::ChartBarActive {} }),
        "chart-bar-negative" => Some(rsx! { chart_bar_negative::ChartBarNegative {} }),
        _ => None,
    }
}
