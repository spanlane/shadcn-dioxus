//! Meter component wrapping `monoxus::meter::MeterRoot` with a styled fill indicator.

use dioxus::prelude::*;
use monoxus::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};

const METER_BASE_CLASS: &str =
    "cn-meter relative flex h-2 w-full items-center overflow-hidden rounded-full bg-primary/20 rtl:rotate-180";
const METER_INDICATOR_CLASS: &str = "cn-meter-indicator size-full flex-1 bg-primary transition-all";

#[derive(Clone, Copy, PartialEq)]
struct MeterContext {
    percent: Signal<f64>,
}

#[must_use]
fn compute_meter_percent(value: f64, min: f64, max: f64) -> f64 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return 0.0;
    }
    let clamped = value.clamp(min, max);
    ((clamped - min) / (max - min) * 100.0).clamp(0.0, 100.0)
}

#[must_use]
fn format_meter_indicator_style(percent: Option<f64>, extra: Option<&str>) -> Option<String> {
    let trimmed_extra = extra.map(str::trim).filter(|s| !s.is_empty());
    match (percent, trimmed_extra) {
        (Some(pct), Some(user_style)) => Some(format!(
            "transform: translateX(-{}%); {user_style}",
            100.0 - pct
        )),
        (Some(pct), None) => Some(format!("transform: translateX(-{}%);", 100.0 - pct)),
        (None, Some(user_style)) => Some(user_style.to_owned()),
        (None, None) => None,
    }
}

/// Properties for [`Meter`].
#[derive(Clone, PartialEq, Props)]
pub struct MeterProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = 0.0)]
    pub min: f64,
    #[props(default = 0.0)]
    pub value: f64,
    #[props(default = 100.0)]
    pub max: f64,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled scalar meter wrapping `monoxus::meter::MeterRoot`.
///
/// Forwards raw `min`, `value`, and `max` to `monoxus::meter::MeterRoot` while
/// computing a clamped `0..=100%` percentage for the default [`MeterIndicator`]
/// fill bar (or any descendant [`MeterIndicator`]).
#[component]
pub fn Meter(props: MeterProps) -> Element {
    let pct = compute_meter_percent(props.value, props.min, props.max);
    let mut percent_sig = use_signal(|| pct);
    if percent_sig.peek().to_bits() != pct.to_bits() {
        percent_sig.set(pct);
    }

    use_context_provider(|| MeterContext {
        percent: percent_sig,
    });

    let merged_class = crate::utils::cn2(METER_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "meter", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::meter::MeterRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            min: props.min,
            value: props.value,
            max: props.max,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                MeterIndicator {}
            }
        }
    }
}

/// Properties for [`MeterIndicator`].
#[derive(Clone, PartialEq, Props)]
pub struct MeterIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Fill bar rendered inside [`Meter`], driven by the clamped meter percentage.
#[component]
pub fn MeterIndicator(props: MeterIndicatorProps) -> Element {
    let pct = try_consume_context::<MeterContext>().map(|ctx| (ctx.percent)());
    let merged_class = crate::utils::cn2(METER_INDICATOR_CLASS, props.class.as_deref());
    let merged_style = format_meter_indicator_style(pct, props.style.as_deref());

    let mut base = Vec::with_capacity(2);
    push_attr_opt(&mut base, "id", props.id);
    base.push(Attribute::new("data-slot", "meter-indicator", None, false));

    let user = collect_user_attrs(Some(merged_class), merged_style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

pub use self::{
    Meter as Root,
    MeterProps as RootProps,
    MeterIndicator as Indicator,
    MeterIndicatorProps as IndicatorProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_meter_percent_clamps_and_handles_edge_ranges() {
        assert_eq!(compute_meter_percent(0.0, 0.0, 100.0), 0.0);
        assert_eq!(compute_meter_percent(60.0, 0.0, 100.0), 60.0);
        assert_eq!(compute_meter_percent(100.0, 0.0, 100.0), 100.0);
        assert_eq!(compute_meter_percent(5.0, 0.0, 10.0), 50.0);
        assert_eq!(compute_meter_percent(150.0, 0.0, 100.0), 100.0);
        assert_eq!(compute_meter_percent(-10.0, 0.0, 100.0), 0.0);
        assert_eq!(compute_meter_percent(50.0, 100.0, 100.0), 0.0);
        assert_eq!(compute_meter_percent(50.0, 100.0, 10.0), 0.0);
        assert_eq!(compute_meter_percent(f64::NAN, 0.0, 100.0), 0.0);
    }

    #[test]
    fn format_meter_indicator_style_merges_transform_and_extra_style() {
        assert_eq!(
            format_meter_indicator_style(Some(75.0), None).as_deref(),
            Some("transform: translateX(-25%);")
        );
        assert_eq!(
            format_meter_indicator_style(Some(50.0), Some("opacity: 0.8;")).as_deref(),
            Some("transform: translateX(-50%); opacity: 0.8;")
        );
        assert_eq!(
            format_meter_indicator_style(None, Some("opacity: 0.5;")).as_deref(),
            Some("opacity: 0.5;")
        );
        assert_eq!(format_meter_indicator_style(None, None), None);
    }

    #[test]
    fn meter_emits_data_slot_and_role_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Meter {
                        min: 0.0,
                        value: 72.0,
                        max: 100.0,
                        class: "tracking-wide",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                match &attr.value {
                                    dioxus::core::AttributeValue::Text(val) => {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                    dioxus::core::AttributeValue::Float(val) => {
                                        out.push((attr.name.to_string(), val.to_string()));
                                    }
                                    dioxus::core::AttributeValue::Int(val) => {
                                        out.push((attr.name.to_string(), val.to_string()));
                                    }
                                    dioxus::core::AttributeValue::Bool(val) => {
                                        out.push((attr.name.to_string(), val.to_string()));
                                    }
                                    _ => {}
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
            attrs.iter().any(|(k, v)| k == "data-slot" && v == "meter"),
            "expected data-slot=meter, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "meter"),
            "expected role=meter, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "aria-valuenow" && v == "72"),
            "expected aria-valuenow=72, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"overflow-hidden"),
            "missing `overflow-hidden` in: {class_val}"
        );
        assert!(
            tokens.contains(&"rtl:rotate-180"),
            "missing component-owned `rtl:rotate-180` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );

        let dedup_rtl = crate::utils::cn2(METER_BASE_CLASS, Some("rtl:rotate-180"));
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
    fn meter_default_and_custom_indicator_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                div {
                    Meter { value: 42.0 }
                    Meter {
                        min: 0.0,
                        value: 80.0,
                        max: 100.0,
                        MeterIndicator { class: "bg-destructive" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
