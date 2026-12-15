//! Rating group component family wrapping `monoxus::rating_group`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub type RatingGroupOrientation = monoxus::rating_group::Orientation;
pub type RatingGroupDirection = monoxus::rating_group::Direction;
pub use monoxus::rating_group::{
    RatingGroupAriaValuetext, RatingGroupItemData, RatingGroupItemState,
};

const RATING_GROUP_BASE_CLASS: &str = "inline-flex items-center gap-1 rounded-md outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 data-[orientation=vertical]:flex-col data-disabled:pointer-events-none data-disabled:opacity-50 data-invalid:ring-destructive/40";
const RATING_GROUP_ITEM_BASE_CLASS: &str = "inline-flex cursor-pointer items-center justify-center rounded-sm transition-transform select-none hover:scale-105 data-disabled:pointer-events-none data-disabled:cursor-not-allowed data-disabled:opacity-50 data-readonly:cursor-default data-readonly:hover:scale-100";

fn render_default_rating_items(items: Vec<RatingGroupItemData>) -> Element {
    rsx! {
        for item in items {
            RatingGroupItem {
                key: "{item.index}",
                index: item.index,
            }
        }
    }
}

#[component]
fn DefaultRatingStar() -> Element {
    let state = monoxus::rating_group::use_rating_group_item_context().state();

    match state {
        RatingGroupItemState::Active => rsx! {
            crate::icons::Star {
                class: "size-5 fill-current text-primary",
            }
        },
        RatingGroupItemState::Partial => rsx! {
            span {
                class: "relative inline-flex size-5 items-center justify-center",
                crate::icons::Star {
                    class: "size-5 text-muted-foreground/40",
                }
                crate::icons::StarHalf {
                    class: "cn-rtl-flip absolute inset-0 size-5 fill-current text-primary",
                }
            }
        },
        RatingGroupItemState::Inactive => rsx! {
            crate::icons::Star {
                class: "size-5 text-muted-foreground/40",
            }
        },
    }
}

/// Properties for [`RatingGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct RatingGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<f64>,
    #[props(default)]
    pub default_value: Option<f64>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<f64>>,
    #[props(default = 0.0)]
    pub min: f64,
    #[props(default = 5)]
    pub max: usize,
    #[props(default = false)]
    pub allow_half: bool,
    #[props(default = true)]
    pub hover_preview: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default)]
    pub orientation: RatingGroupOrientation,
    #[props(default)]
    pub dir: Option<RatingGroupDirection>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default)]
    pub aria_valuetext: Option<RatingGroupAriaValuetext>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_items: Option<Callback<Vec<RatingGroupItemData>, Element>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_pointer_leave: Option<EventHandler<PointerEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Interactive slider-based star rating group wrapping `monoxus::rating_group::RatingGroupRoot`.
///
/// Automatically renders `0..max` styled [`RatingGroupItem`] stars when both
/// `children` and `render_items` are omitted.
#[component]
pub fn RatingGroup(props: RatingGroupProps) -> Element {
    let merged_class = crate::utils::cn2(RATING_GROUP_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "rating-group", None, false)],
        props.attributes,
    );

    let has_custom_children = props.children.is_some();
    let effective_render_items = match (props.render_items, has_custom_children) {
        (Some(cb), _) => Some(cb),
        (None, true) => None,
        (None, false) => Some(Callback::new(render_default_rating_items)),
    };

    rsx! {
        monoxus::rating_group::RatingGroupRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            min: props.min,
            max: props.max,
            allow_half: props.allow_half,
            hover_preview: props.hover_preview,
            disabled: props.disabled,
            read_only: props.read_only,
            required: props.required,
            invalid: props.invalid,
            orientation: props.orientation,
            dir: props.dir,
            name: props.name,
            form: props.form,
            aria_describedby: props.aria_describedby,
            aria_valuetext: props.aria_valuetext,
            child: props.child,
            render_items: effective_render_items,
            on_key_down: props.on_key_down,
            on_pointer_leave: props.on_pointer_leave,
            on_blur: props.on_blur,
            on_focus: props.on_focus,
            on_mounted: props.on_mounted,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            }
        }
    }
}

/// Properties for [`RatingGroupItem`].
#[derive(Clone, PartialEq, Props)]
pub struct RatingGroupItemProps {
    pub index: usize,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_pointer_move: Option<EventHandler<PointerEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Individual star item inside [`RatingGroup`] wrapping `monoxus::rating_group::RatingGroupItem`.
///
/// When `children` is omitted, renders a reactive Lucide [`crate::icons::Star`]
/// / [`crate::icons::StarHalf`] indicator driven by the item's `Active`,
/// `Partial`, or `Inactive` state.
#[component]
pub fn RatingGroupItem(props: RatingGroupItemProps) -> Element {
    let merged_class = crate::utils::cn2(RATING_GROUP_ITEM_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "rating-group-item",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::rating_group::RatingGroupItem {
            index: props.index,
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            child: props.child,
            on_click: props.on_click,
            on_pointer_move: props.on_pointer_move,
            on_mounted: props.on_mounted,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                DefaultRatingStar {}
            }
        }
    }
}

pub use self::{
    RatingGroup as Root,
    RatingGroupProps as RootProps,
    RatingGroupItem as Item,
    RatingGroupItemProps as ItemProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rating_group_emits_data_slot_and_slider_role_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    RatingGroup {
                        default_value: Some(3.5),
                        max: 5,
                        allow_half: true,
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
                .any(|(k, v)| k == "data-slot" && v == "rating-group"),
            "expected data-slot=rating-group, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "slider"),
            "expected role=slider, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "aria-valuenow" && v == "3.5"),
            "expected aria-valuenow=3.5, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"inline-flex"),
            "missing `inline-flex` in: {class_val}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing custom token `tracking-wide` in: {class_val}"
        );
    }

    #[test]
    fn rating_group_items_render_active_partial_and_inactive_states_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let states: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let states_in_dom = states.clone();

        let mut dom = VirtualDom::new_with_props(
            |states: Rc<RefCell<Vec<String>>>| {
                let s0 = states.clone();
                let s1 = states.clone();
                let s2 = states.clone();
                rsx! {
                    RatingGroup {
                        default_value: Some(1.5),
                        max: 3,
                        allow_half: true,
                        RatingGroupItem {
                            index: 0,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                if let Some(val) = attrs.iter().find_map(|a| {
                                    (a.name == "data-state").then(|| match &a.value {
                                        dioxus::core::AttributeValue::Text(t) => Some(t.clone()),
                                        _ => None,
                                    }).flatten()
                                }) {
                                    s0.borrow_mut().push(val);
                                }
                                rsx! { div { ..attrs } }
                            }),
                        }
                        RatingGroupItem {
                            index: 1,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                if let Some(val) = attrs.iter().find_map(|a| {
                                    (a.name == "data-state").then(|| match &a.value {
                                        dioxus::core::AttributeValue::Text(t) => Some(t.clone()),
                                        _ => None,
                                    }).flatten()
                                }) {
                                    s1.borrow_mut().push(val);
                                }
                                rsx! { div { ..attrs } }
                            }),
                        }
                        RatingGroupItem {
                            index: 2,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                if let Some(val) = attrs.iter().find_map(|a| {
                                    (a.name == "data-state").then(|| match &a.value {
                                        dioxus::core::AttributeValue::Text(t) => Some(t.clone()),
                                        _ => None,
                                    }).flatten()
                                }) {
                                    s2.borrow_mut().push(val);
                                }
                                rsx! { div { ..attrs } }
                            }),
                        }
                    }
                }
            },
            states_in_dom,
        );
        dom.rebuild_in_place();

        assert_eq!(&*states.borrow(), &["active", "partial", "inactive"]);
    }

    #[test]
    fn rating_group_default_stars_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                RatingGroup {
                    default_value: Some(3.5),
                    max: 5,
                    allow_half: true,
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "class" && val.split_whitespace().any(|t| t == "cn-rtl-flip")
            )),
            "expected cn-rtl-flip on StarHalf in partial rating item"
        );
    }
}
