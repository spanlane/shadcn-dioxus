//! Progress bar component wrapping `monoxus::progress::{ProgressRoot, ProgressIndicator}`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

const PROGRESS_BASE_CLASS: &str =
    "cn-progress relative flex w-full items-center overflow-x-hidden rtl:rotate-180";
const PROGRESS_INDICATOR_CLASS: &str = "cn-progress-indicator size-full flex-1 transition-all";
const PROGRESS_INDETERMINATE_INDICATOR_CLASS: &str =
    "cn-progress-indicator h-full w-2/5 rounded-full animate-pulse transition-all";

#[must_use]
fn progress_indicator_class(is_indeterminate: bool) -> String {
    let base = if is_indeterminate {
        PROGRESS_INDETERMINATE_INDICATOR_CLASS
    } else {
        PROGRESS_INDICATOR_CLASS
    };
    crate::utils::cn2(base, None)
}

#[must_use]
fn progress_indicator_style(value: Option<f64>, min: f64, max: f64) -> Option<String> {
    value.map(|_| {
        let pct = compute_progress_percent(value, min, max);
        format!("transform: translateX(-{}%);", 100.0 - pct)
    })
}

#[must_use]
fn compute_progress_percent(value: Option<f64>, min: f64, max: f64) -> f64 {
    let Some(val) = value else {
        return 0.0;
    };
    if !val.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return 0.0;
    }
    let clamped = val.clamp(min, max);
    ((clamped - min) / (max - min) * 100.0).clamp(0.0, 100.0)
}

/// Properties for [`Progress`].
#[derive(Clone, PartialEq, Props)]
pub struct ProgressProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<f64>,
    #[props(default = 0.0)]
    pub min: f64,
    #[props(default = 100.0)]
    pub max: f64,
    #[props(default)]
    pub get_value_label: Option<Callback<(f64, f64), String>>,
    #[props(default = false)]
    pub loaded_state_alias: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled progress indicator wrapping `monoxus::progress::ProgressRoot`.
#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let is_indeterminate = props.value.is_none();
    let indicator_style = progress_indicator_style(props.value, props.min, props.max);
    let merged_class = crate::utils::cn2(PROGRESS_BASE_CLASS, props.class.as_deref());
    let indicator_class = progress_indicator_class(is_indeterminate);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "progress", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::progress::ProgressRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            min: props.min,
            max: props.max,
            get_value_label: props.get_value_label,
            loaded_state_alias: props.loaded_state_alias,
            child: props.child,
            attributes: attributes,
            monoxus::progress::ProgressIndicator {
                class: indicator_class,
                style: indicator_style,
                attributes: vec![Attribute::new(
                    "data-slot",
                    "progress-indicator",
                    None,
                    false,
                )],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_progress_percent_clamps_and_handles_ranges() {
        assert_eq!(compute_progress_percent(None, 0.0, 100.0), 0.0);
        assert_eq!(compute_progress_percent(Some(0.0), 0.0, 100.0), 0.0);
        assert_eq!(compute_progress_percent(Some(60.0), 0.0, 100.0), 60.0);
        assert_eq!(compute_progress_percent(Some(100.0), 0.0, 100.0), 100.0);
        assert_eq!(compute_progress_percent(Some(5.0), 0.0, 10.0), 50.0);
        assert_eq!(compute_progress_percent(Some(150.0), 0.0, 100.0), 100.0);
        assert_eq!(compute_progress_percent(Some(-10.0), 0.0, 100.0), 0.0);
        assert_eq!(compute_progress_percent(Some(50.0), 100.0, 100.0), 0.0);
    }

    #[test]
    fn progress_emits_data_slot_and_role_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Progress {
                        value: Some(66.0),
                        class: "tracking-wide",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { div { ..attrs } }
                        }),
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "progress"),
            "expected data-slot=progress, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "progressbar"),
            "expected role=progressbar, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"overflow-x-hidden"),
            "missing `overflow-x-hidden` in: {class_val}"
        );
        assert!(
            tokens.contains(&"rtl:rotate-180"),
            "missing component-owned `rtl:rotate-180` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );
    }

    #[test]
    fn progress_indeterminate_and_rtl_classes_are_component_owned() {
        let indet_class = progress_indicator_class(true);
        let indet_tokens: Vec<&str> = indet_class.split_whitespace().collect();
        assert!(
            indet_tokens.contains(&"animate-pulse"),
            "expected animate-pulse for indeterminate indicator: {indet_class}"
        );
        assert!(
            indet_tokens.contains(&"w-2/5"),
            "expected visible partial width for indeterminate indicator: {indet_class}"
        );
        assert_eq!(progress_indicator_style(None, 0.0, 100.0), None);

        let det_class = progress_indicator_class(false);
        let det_tokens: Vec<&str> = det_class.split_whitespace().collect();
        assert!(det_tokens.contains(&"size-full"), "got: {det_class}");
        assert!(!det_tokens.contains(&"animate-pulse"), "got: {det_class}");
        assert_eq!(
            progress_indicator_style(Some(66.0), 0.0, 100.0).as_deref(),
            Some("transform: translateX(-34%);")
        );

        let dedup_rtl = crate::utils::cn2(PROGRESS_BASE_CLASS, Some("rtl:rotate-180"));
        assert_eq!(
            dedup_rtl
                .split_whitespace()
                .filter(|&t| t == "rtl:rotate-180")
                .count(),
            1,
            "rtl:rotate-180 must deduplicate when caller also passes it: {dedup_rtl}"
        );
    }

    #[test]
    fn progress_default_mounts_indicator_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                div {
                    Progress { value: Some(42.0) }
                    Progress { value: None }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
