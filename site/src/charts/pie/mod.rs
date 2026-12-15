use dioxus::prelude::*;

pub mod chart_pie_donut;
pub mod chart_pie_donut_active;
pub mod chart_pie_donut_text;
pub mod chart_pie_interactive;
pub mod chart_pie_label;
pub mod chart_pie_label_custom;
pub mod chart_pie_label_list;
pub mod chart_pie_legend;
pub mod chart_pie_separator_none;
pub mod chart_pie_simple;
pub mod chart_pie_stacked;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-pie-simple" => Some(rsx! { chart_pie_simple::ChartPieSimple {} }),
        "chart-pie-separator-none" => {
            Some(rsx! { chart_pie_separator_none::ChartPieSeparatorNone {} })
        }
        "chart-pie-label" => Some(rsx! { chart_pie_label::ChartPieLabel {} }),
        "chart-pie-label-custom" => Some(rsx! { chart_pie_label_custom::ChartPieLabelCustom {} }),
        "chart-pie-label-list" => Some(rsx! { chart_pie_label_list::ChartPieLabelList {} }),
        "chart-pie-legend" => Some(rsx! { chart_pie_legend::ChartPieLegend {} }),
        "chart-pie-donut" => Some(rsx! { chart_pie_donut::ChartPieDonut {} }),
        "chart-pie-donut-active" => Some(rsx! { chart_pie_donut_active::ChartPieDonutActive {} }),
        "chart-pie-donut-text" => Some(rsx! { chart_pie_donut_text::ChartPieDonutText {} }),
        "chart-pie-stacked" => Some(rsx! { chart_pie_stacked::ChartPieStacked {} }),
        "chart-pie-interactive" => Some(rsx! { chart_pie_interactive::ChartPieInteractive {} }),
        _ => None,
    }
}
