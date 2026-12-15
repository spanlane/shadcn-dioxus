use dioxus::prelude::*;

pub mod chart_tooltip_advanced;
pub mod chart_tooltip_default;
pub mod chart_tooltip_formatter;
pub mod chart_tooltip_icons;
pub mod chart_tooltip_indicator_line;
pub mod chart_tooltip_indicator_none;
pub mod chart_tooltip_label_custom;
pub mod chart_tooltip_label_formatter;
pub mod chart_tooltip_label_none;

pub fn render(id: &str) -> Option<Element> {
    match id {
        "chart-tooltip-default" => Some(rsx! { chart_tooltip_default::ChartTooltipDefault {} }),
        "chart-tooltip-indicator-line" => {
            Some(rsx! { chart_tooltip_indicator_line::ChartTooltipIndicatorLine {} })
        }
        "chart-tooltip-indicator-none" => {
            Some(rsx! { chart_tooltip_indicator_none::ChartTooltipIndicatorNone {} })
        }
        "chart-tooltip-label-custom" => {
            Some(rsx! { chart_tooltip_label_custom::ChartTooltipLabelCustom {} })
        }
        "chart-tooltip-label-formatter" => {
            Some(rsx! { chart_tooltip_label_formatter::ChartTooltipLabelFormatter {} })
        }
        "chart-tooltip-label-none" => {
            Some(rsx! { chart_tooltip_label_none::ChartTooltipLabelNone {} })
        }
        "chart-tooltip-formatter" => {
            Some(rsx! { chart_tooltip_formatter::ChartTooltipFormatter {} })
        }
        "chart-tooltip-icons" => Some(rsx! { chart_tooltip_icons::ChartTooltipIcons {} }),
        "chart-tooltip-advanced" => Some(rsx! { chart_tooltip_advanced::ChartTooltipAdvanced {} }),
        _ => None,
    }
}
