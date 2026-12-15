//! Toggle group components wrapping `monoxus::toggle_group`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::shared::Direction;

use crate::ui::toggle::{ToggleSize, ToggleVariant, toggle_variants};

pub use monoxus::toggle_group::{ToggleGroupMode, ToggleGroupOrientation};

const TOGGLE_GROUP_BASE_CLASS: &str = "cn-toggle-group group/toggle-group flex w-fit flex-row items-center gap-[--spacing(var(--gap))] data-vertical:flex-col data-vertical:items-stretch";
const TOGGLE_GROUP_ITEM_BASE_CLASS: &str = "cn-toggle-group-item shrink-0 focus:z-10 focus-visible:z-10 group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:border-s-0 group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:border-t-0 group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-s group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-t";

/// Shared styling context provided by [`ToggleGroup`] to descendant [`ToggleGroupItem`]s.
#[derive(Clone, Copy, PartialEq)]
pub struct ToggleGroupContext {
    pub variant: Signal<Option<ToggleVariant>>,
    pub size: Signal<Option<ToggleSize>>,
    pub spacing: Signal<u32>,
    pub orientation: Signal<ToggleGroupOrientation>,
}

const fn toggle_group_gap_class(spacing: u32) -> &'static str {
    match spacing {
        0 => "gap-0",
        1 => "gap-1",
        2 => "gap-2",
        3 => "gap-3",
        4 => "gap-4",
        _ => "",
    }
}

fn format_toggle_group_style(spacing: u32, extra: Option<&str>) -> String {
    let gap_css = if spacing <= 4 {
        format!("--gap: {spacing};")
    } else {
        let rem = f64::from(spacing) * 0.25;
        format!("--gap: {spacing}; gap: {rem}rem;")
    };
    match extra.map(str::trim).filter(|s| !s.is_empty()) {
        Some(user_style) => format!("{gap_css} {user_style}"),
        None => gap_css,
    }
}

/// Properties for [`ToggleGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ToggleGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub variant: Option<ToggleVariant>,
    #[props(default)]
    pub size: Option<ToggleSize>,
    #[props(default = 2)]
    pub spacing: u32,
    #[props(default)]
    pub r#type: ToggleGroupMode,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default = true)]
    pub roving_focus: bool,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default)]
    pub orientation: ToggleGroupOrientation,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default, into)]
    pub role: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Set of two-state toggle buttons wrapping `monoxus::toggle_group::ToggleGroupRoot`.
#[component]
pub fn ToggleGroup(props: ToggleGroupProps) -> Element {
    let mut variant_sig = use_signal(|| props.variant);
    if *variant_sig.peek() != props.variant {
        variant_sig.set(props.variant);
    }
    let mut size_sig = use_signal(|| props.size);
    if *size_sig.peek() != props.size {
        size_sig.set(props.size);
    }
    let mut spacing_sig = use_signal(|| props.spacing);
    if *spacing_sig.peek() != props.spacing {
        spacing_sig.set(props.spacing);
    }
    let mut orientation_sig = use_signal(|| props.orientation);
    if *orientation_sig.peek() != props.orientation {
        orientation_sig.set(props.orientation);
    }

    use_context_provider(|| ToggleGroupContext {
        variant: variant_sig,
        size: size_sig,
        spacing: spacing_sig,
        orientation: orientation_sig,
    });

    let merged_class = crate::utils::cn([
        TOGGLE_GROUP_BASE_CLASS,
        toggle_group_gap_class(props.spacing),
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged_style = format_toggle_group_style(props.spacing, props.style.as_deref());

    let mut slot_attrs = Vec::with_capacity(4);
    slot_attrs.push(Attribute::new("data-slot", "toggle-group", None, false));
    if let Some(variant) = props.variant {
        slot_attrs.push(Attribute::new(
            "data-variant",
            variant.as_str(),
            None,
            false,
        ));
    }
    if let Some(size) = props.size {
        slot_attrs.push(Attribute::new("data-size", size.as_str(), None, false));
    }
    slot_attrs.push(Attribute::new(
        "data-spacing",
        props.spacing.to_string(),
        None,
        false,
    ));
    let attributes = merge_props(slot_attrs, props.attributes);

    rsx! {
        monoxus::toggle_group::ToggleGroupRoot {
            id: props.id,
            class: merged_class,
            style: merged_style,
            r#type: props.r#type,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            values: props.values,
            default_values: props.default_values,
            on_values_change: props.on_values_change,
            disabled: props.disabled,
            invalid: props.invalid,
            aria_describedby: props.aria_describedby,
            on_focus_out: props.on_focus_out,
            roving_focus: props.roving_focus,
            loop_focus: props.loop_focus,
            orientation: props.orientation,
            dir: props.dir,
            role: props.role,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToggleGroupItem`].
#[derive(Clone, PartialEq, Props)]
pub struct ToggleGroupItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default)]
    pub variant: ToggleVariant,
    #[props(default)]
    pub size: ToggleSize,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Individual toggle button inside [`ToggleGroup`] wrapping `monoxus::toggle_group::ToggleGroupItem`.
#[component]
pub fn ToggleGroupItem(props: ToggleGroupItemProps) -> Element {
    let ctx = try_consume_context::<ToggleGroupContext>();
    let resolved_variant = ctx.and_then(|c| (c.variant)()).unwrap_or(props.variant);
    let resolved_size = ctx.and_then(|c| (c.size)()).unwrap_or(props.size);
    let resolved_spacing = ctx.map_or(2, |c| (c.spacing)());

    let toggle_classes = toggle_variants(resolved_variant, resolved_size, None);
    let merged_class = crate::utils::cn([
        TOGGLE_GROUP_ITEM_BASE_CLASS,
        toggle_classes.as_str(),
        props.class.as_deref().unwrap_or_default(),
    ]);

    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "toggle-group-item", None, false),
            Attribute::new("data-variant", resolved_variant.as_str(), None, false),
            Attribute::new("data-size", resolved_size.as_str(), None, false),
            Attribute::new("data-spacing", resolved_spacing.to_string(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::toggle_group::ToggleGroupItem {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_blur: props.on_blur,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

pub use self::{
    ToggleGroup as Root,
    ToggleGroupProps as RootProps,
    ToggleGroupItem as Item,
    ToggleGroupItemProps as ItemProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_toggle_group_style_omits_inline_gap_for_tailwind_spacings_and_keeps_fallback() {
        assert_eq!(format_toggle_group_style(0, None), "--gap: 0;");
        assert_eq!(format_toggle_group_style(2, None), "--gap: 2;");
        assert_eq!(
            format_toggle_group_style(4, Some("opacity: 0.9;")),
            "--gap: 4; opacity: 0.9;"
        );
        assert_eq!(
            format_toggle_group_style(6, None),
            "--gap: 6; gap: 1.5rem;"
        );

        let overridden = crate::utils::cn([
            TOGGLE_GROUP_BASE_CLASS,
            toggle_group_gap_class(2),
            "gap-6",
        ]);
        let tokens: Vec<&str> = overridden.split_whitespace().collect();
        assert!(tokens.contains(&"gap-6"), "got: {overridden}");
        assert!(
            !tokens.contains(&"gap-2"),
            "caller gap-6 must override default gap-2: {overridden}"
        );
    }

    #[test]
    fn toggle_group_propagates_context_to_items() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    ToggleGroup {
                        variant: Some(ToggleVariant::Outline),
                        size: Some(ToggleSize::Sm),
                        spacing: 0,
                        default_value: "bold",
                        ToggleGroupItem {
                            value: "bold",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = captured.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { button { ..attrs } }
                            }),
                            "B"
                        }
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
                .any(|(k, v)| k == "data-slot" && v == "toggle-group-item"),
            "expected data-slot=toggle-group-item, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "outline"),
            "expected inherited data-variant=outline, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-size" && v == "sm"),
            "expected inherited data-size=sm, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "data-spacing" && v == "0"),
            "expected inherited data-spacing=0, got: {attrs:?}"
        );
    }
}
