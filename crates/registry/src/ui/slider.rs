//! Slider component wrapping `monoxus::slider`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::foundation::shared::Direction;
pub use monoxus::slider::Orientation as SliderOrientation;
pub use monoxus::slider::{SliderThumbAlignment, SliderThumbOrderPolicy, SliderValue};

const SLIDER_BASE_CLASS: &str = "cn-slider relative flex w-full touch-none items-center select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:w-auto data-vertical:flex-col";
const SLIDER_TRACK_CLASS: &str =
    "cn-slider-track relative grow overflow-hidden data-horizontal:w-full data-vertical:h-full";
const SLIDER_RANGE_CLASS: &str =
    "cn-slider-range absolute select-none data-horizontal:h-full data-vertical:w-full";
const SLIDER_THUMB_CLASS: &str =
    "cn-slider-thumb block shrink-0 select-none data-disabled:pointer-events-none data-disabled:opacity-50";

#[must_use]
fn resolve_thumb_count(value: Option<&SliderValue>, default_value: Option<&SliderValue>) -> usize {
    match value.or(default_value) {
        Some(SliderValue::Multiple(values)) if !values.is_empty() => values.len(),
        _ => 1,
    }
}

/// Properties for [`Slider`].
#[derive(Clone, PartialEq, Props)]
pub struct SliderProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<SliderValue>,
    #[props(default)]
    pub default_value: Option<SliderValue>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<SliderValue>>,
    #[props(default)]
    pub on_value_commit: Option<EventHandler<SliderValue>>,
    #[props(default = 0.0)]
    pub min: f64,
    #[props(default = 100.0)]
    pub max: f64,
    #[props(default = 1.0)]
    pub step: f64,
    #[props(default)]
    pub steps: Option<Vec<f64>>,
    #[props(default = 0)]
    pub min_steps_between_thumbs: usize,
    #[props(default)]
    pub order_policy: SliderThumbOrderPolicy,
    #[props(default)]
    pub thumb_alignment: SliderThumbAlignment,
    #[props(default)]
    pub orientation: SliderOrientation,
    #[props(default)]
    pub dir: Option<monoxus::foundation::shared::Direction>,
    #[props(default = false)]
    pub inverted: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Styled range slider wrapping `monoxus::slider::{SliderRoot, SliderTrack, SliderRange, SliderThumb}`.
#[component]
pub fn Slider(props: SliderProps) -> Element {
    let thumb_count = resolve_thumb_count(props.value.as_ref(), props.default_value.as_ref());
    let merged_class = crate::utils::cn2(SLIDER_BASE_CLASS, props.class.as_deref());
    let track_class = crate::utils::cn2(SLIDER_TRACK_CLASS, None);
    let range_class = crate::utils::cn2(SLIDER_RANGE_CLASS, None);
    let thumb_class = crate::utils::cn2(SLIDER_THUMB_CLASS, None);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "slider", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::slider::SliderRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_value_commit: props.on_value_commit,
            min: props.min,
            max: props.max,
            step: props.step,
            steps: props.steps,
            min_steps_between_thumbs: props.min_steps_between_thumbs,
            order_policy: props.order_policy,
            thumb_alignment: props.thumb_alignment,
            orientation: props.orientation,
            dir: props.dir,
            inverted: props.inverted,
            disabled: props.disabled,
            required: props.required,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            name: props.name,
            form: props.form,
            child: props.child,
            attributes: attributes,
            monoxus::slider::SliderTrack {
                class: track_class,
                attributes: vec![Attribute::new("data-slot", "slider-track", None, false)],
                monoxus::slider::SliderRange {
                    class: range_class,
                    attributes: vec![Attribute::new("data-slot", "slider-range", None, false)],
                }
            }
            for index in 0..thumb_count {
                monoxus::slider::SliderThumb {
                    key: "{index}",
                    index: index,
                    class: thumb_class.clone(),
                    attributes: vec![Attribute::new("data-slot", "slider-thumb", None, false)],
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_thumb_count_handles_default_single_and_multiple() {
        assert_eq!(resolve_thumb_count(None, None), 1);
        assert_eq!(
            resolve_thumb_count(Some(&SliderValue::Single(50.0)), None),
            1
        );
        assert_eq!(
            resolve_thumb_count(None, Some(&SliderValue::Multiple(vec![20.0, 80.0]))),
            2
        );
        assert_eq!(
            resolve_thumb_count(
                Some(&SliderValue::Multiple(vec![10.0, 40.0, 90.0])),
                Some(&SliderValue::Single(50.0)),
            ),
            3
        );
        assert_eq!(
            resolve_thumb_count(Some(&SliderValue::Multiple(vec![])), None),
            1
        );
    }

    #[test]
    fn slider_mounts_single_and_multi_thumb_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                div {
                    Slider { default_value: Some(SliderValue::Single(33.0)), class: "tracking-wide" }
                    Slider { default_value: Some(SliderValue::Multiple(vec![25.0, 75.0])) }
                }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn slider_thumb_uses_data_disabled_classes_instead_of_disabled_pseudo() {
        let tokens: Vec<&str> = SLIDER_THUMB_CLASS.split_whitespace().collect();
        assert!(
            tokens.contains(&"data-disabled:pointer-events-none"),
            "expected data-disabled:pointer-events-none in: {SLIDER_THUMB_CLASS}"
        );
        assert!(
            tokens.contains(&"data-disabled:opacity-50"),
            "expected data-disabled:opacity-50 in: {SLIDER_THUMB_CLASS}"
        );
        assert!(
            !tokens.iter().any(|t| t.starts_with("disabled:")),
            "SliderThumb renders <span> and must not rely on :disabled pseudo-class: {SLIDER_THUMB_CLASS}"
        );

        let mut dom = VirtualDom::new(|| {
            rsx! {
                Slider { default_value: Some(SliderValue::Single(50.0)), disabled: true }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let has_thumb_class = mutations.edits.iter().any(|edit| match edit {
            dioxus::core::Mutation::SetAttribute {
                name,
                value: dioxus::core::AttributeValue::Text(val),
                ..
            } if name == "class" => {
                let toks: Vec<&str> = val.split_whitespace().collect();
                toks.contains(&"cn-slider-thumb")
                    && toks.contains(&"data-disabled:pointer-events-none")
                    && toks.contains(&"data-disabled:opacity-50")
            }
            _ => false,
        });
        assert!(
            has_thumb_class,
            "expected mounted SliderThumb class to contain data-disabled: tokens"
        );
    }
}
