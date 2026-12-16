//! Accessible form field layout and validation components wrapping `monoxus::field`.

use dioxus::prelude::*;
use monoxus::field::FieldErrorChildState;
use monoxus::foundation::compose::{ChildProps, collect_user_attrs, merge_props};

use crate::ui::separator::Separator as UiSeparator;

pub use monoxus::field::{
    FieldControl, FieldControlProps, FieldErrorLiveMode, FieldLegendVariant, FieldOrientation,
    use_field_control,
};

const FIELD_SET_BASE_CLASS: &str = "cn-field-set flex flex-col";
const FIELD_LEGEND_BASE_CLASS: &str = "cn-field-legend";
const FIELD_GROUP_BASE_CLASS: &str =
    "cn-field-group group/field-group @container/field-group flex w-full flex-col";
const FIELD_BASE_CLASS: &str = "cn-field group/field flex w-full";
const FIELD_ORIENTATION_VERTICAL_CLASS: &str =
    "cn-field-orientation-vertical flex-col *:w-full [&>.sr-only]:w-auto";
const FIELD_ORIENTATION_HORIZONTAL_CLASS: &str = "cn-field-orientation-horizontal flex-row items-center has-[>[data-slot=field-content]]:items-start *:data-[slot=field-label]:flex-auto has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px";
const FIELD_ORIENTATION_RESPONSIVE_CLASS: &str = "cn-field-orientation-responsive flex-col *:w-full @md/field-group:flex-row @md/field-group:items-center @md/field-group:*:w-auto @md/field-group:has-[>[data-slot=field-content]]:items-start @md/field-group:*:data-[slot=field-label]:flex-auto [&>.sr-only]:w-auto @md/field-group:has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px";
const FIELD_CONTENT_BASE_CLASS: &str =
    "cn-field-content group/field-content flex flex-1 flex-col leading-snug";
const FIELD_LABEL_BASE_CLASS: &str = "cn-label cn-field-label group/field-label peer/field-label flex w-fit items-center select-none group-data-disabled:pointer-events-none peer-disabled:cursor-not-allowed data-disabled:pointer-events-none has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col";
const FIELD_TITLE_BASE_CLASS: &str = "cn-field-title flex w-fit items-center";
const FIELD_DESCRIPTION_BASE_CLASS: &str = "cn-field-description leading-normal font-normal group-has-data-horizontal/field:text-balance last:mt-0 nth-last-2:-mt-1 [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary";
const FIELD_SEPARATOR_BASE_CLASS: &str = "cn-field-separator relative";
const FIELD_SEPARATOR_CONTENT_CLASS: &str =
    "cn-field-separator-content relative mx-auto block w-fit bg-background";
const FIELD_ERROR_BASE_CLASS: &str = "cn-field-error font-normal [&_ul]:ms-4 [&_ul]:flex [&_ul]:list-disc [&_ul]:flex-col [&_ul]:gap-1";

/// Computes the merged Tailwind class list for [`Field`] given its orientation
/// and optional caller class override.
#[must_use]
pub fn field_variants(orientation: FieldOrientation, class: Option<&str>) -> String {
    let orientation_class = match orientation {
        FieldOrientation::Vertical => FIELD_ORIENTATION_VERTICAL_CLASS,
        FieldOrientation::Horizontal => FIELD_ORIENTATION_HORIZONTAL_CLASS,
        FieldOrientation::Responsive => FIELD_ORIENTATION_RESPONSIVE_CLASS,
    };
    crate::utils::cn([
        FIELD_BASE_CLASS,
        orientation_class,
        class.unwrap_or_default(),
    ])
}

/// Properties for [`FieldSet`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldSetProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default = false)]
    pub invalid: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub orientation: FieldOrientation,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Semantic `<fieldset>` grouping related form fields, wrapping `monoxus::field::FieldSet`.
#[component]
pub fn FieldSet(props: FieldSetProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_SET_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "field-set", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::field::FieldSet {
            id: props.id,
            class: merged_class,
            style: props.style,
            name: props.name,
            invalid: props.invalid,
            disabled: props.disabled,
            required: props.required,
            read_only: props.read_only,
            orientation: props.orientation,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`FieldLegend`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldLegendProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub variant: FieldLegendVariant,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Caption `<legend>` for a [`FieldSet`], wrapping `monoxus::field::FieldLegend`.
#[component]
pub fn FieldLegend(props: FieldLegendProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_LEGEND_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "field-legend", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::field::FieldLegend {
            id: props.id,
            class: merged_class,
            style: props.style,
            variant: props.variant,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`FieldGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Vertical layout container coordinating responsive spacing across multiple [`Field`]s.
#[component]
pub fn FieldGroup(props: FieldGroupProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_GROUP_BASE_CLASS, props.class.as_deref());
    let mut base = Vec::with_capacity(2);
    if let Some(id) = props.id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new("data-slot", "field-group", None, false));
    let user = collect_user_attrs(Some(merged_class), props.style, props.attributes);
    let merged = merge_props(base, user);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`Field`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default = false)]
    pub invalid: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub orientation: FieldOrientation,
    #[props(default = Some("group"))]
    pub role: Option<&'static str>,
    /// Blitz `:has(>[data-slot=field-content])` fallback: applies `items-start` when true.
    #[props(default)]
    pub has_content: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Accessible form field container wrapping `monoxus::field::FieldRoot`.
#[component]
pub fn Field(props: FieldProps) -> Element {
    let base_class = field_variants(props.orientation, None);
    let merged_class = crate::utils::cn([
        base_class.as_str(),
        if props.has_content { "items-start" } else { "" },
        props.class.as_deref().unwrap_or_default(),
    ]);

    let mut slot_attrs = Vec::with_capacity(3);
    slot_attrs.push(Attribute::new("data-slot", "field", None, false));
    if props.invalid {
        slot_attrs.push(Attribute::new("data-invalid", "true", None, false));
    }
    if props.disabled {
        slot_attrs.push(Attribute::new("data-disabled", "true", None, false));
    }
    let attributes = merge_props(slot_attrs, props.attributes);

    rsx! {
        monoxus::field::FieldRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            name: props.name,
            invalid: props.invalid,
            disabled: props.disabled,
            required: props.required,
            read_only: props.read_only,
            orientation: props.orientation,
            role: props.role,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`FieldContent`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Flex column grouping a field's label, description, and validation text.
#[component]
pub fn FieldContent(props: FieldContentProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_CONTENT_BASE_CLASS, props.class.as_deref());
    let mut base = Vec::with_capacity(2);
    if let Some(id) = props.id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new("data-slot", "field-content", None, false));
    let user = collect_user_attrs(Some(merged_class), props.style, props.attributes);
    let merged = merge_props(base, user);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`FieldLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldLabelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub r#for: Option<String>,
    /// Blitz `:has(>[data-slot=field])` fallback: applies `w-full flex-col` when true.
    #[props(default)]
    pub has_field: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mouse_down: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Form label auto-paired with its enclosing [`Field`] or [`FieldControl`], wrapping `monoxus::field::FieldLabel`.
#[component]
pub fn FieldLabel(props: FieldLabelProps) -> Element {
    let merged_class = crate::utils::cn([
        FIELD_LABEL_BASE_CLASS,
        if props.has_field {
            "w-full flex-col"
        } else {
            ""
        },
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "field-label", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::field::FieldLabel {
            id: props.id,
            class: merged_class,
            style: props.style,
            r#for: props.r#for,
            child: props.child,
            on_click: props.on_click,
            on_mouse_down: props.on_mouse_down,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`FieldTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldTitleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Non-`<label>` title element for a [`Field`] emitting `data-slot="field-label"`.
#[component]
pub fn FieldTitle(props: FieldTitleProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_TITLE_BASE_CLASS, props.class.as_deref());
    let mut base = Vec::with_capacity(2);
    if let Some(id) = props.id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new("data-slot", "field-label", None, false));
    let user = collect_user_attrs(Some(merged_class), props.style, props.attributes);
    let merged = merge_props(base, user);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`FieldDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldDescriptionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Helper text registered into the enclosing field's `aria-describedby`, wrapping `monoxus::field::FieldDescription`.
#[component]
pub fn FieldDescription(props: FieldDescriptionProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_DESCRIPTION_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "field-description",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::field::FieldDescription {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`FieldSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Horizontal divider with optional centered label between form field sections.
#[component]
pub fn FieldSeparator(props: FieldSeparatorProps) -> Element {
    let has_content = props.children.is_some();
    let merged_class = crate::utils::cn2(FIELD_SEPARATOR_BASE_CLASS, props.class.as_deref());

    let mut base = Vec::with_capacity(3);
    if let Some(id) = props.id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new("data-slot", "field-separator", None, false));
    base.push(Attribute::new(
        "data-content",
        if has_content { "true" } else { "false" },
        None,
        false,
    ));
    let user = collect_user_attrs(Some(merged_class), props.style, props.attributes);
    let merged = merge_props(base, user);

    rsx! {
        div {
            ..merged,
            UiSeparator { class: "absolute inset-0 top-1/2" }
            if let Some(children) = props.children {
                span {
                    class: FIELD_SEPARATOR_CONTENT_CLASS,
                    "data-slot": "field-separator-content",
                    {children}
                }
            }
        }
    }
}

/// Properties for [`FieldError`].
#[derive(Clone, PartialEq, Props)]
pub struct FieldErrorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub errors: Vec<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub live_mode: FieldErrorLiveMode,
    #[props(default)]
    pub child: Option<Callback<ChildProps<FieldErrorChildState>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Validation error container with built-in message deduplication wrapping `monoxus::field::FieldError`.
#[component]
pub fn FieldError(props: FieldErrorProps) -> Element {
    let merged_class = crate::utils::cn2(FIELD_ERROR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "field-error", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::field::FieldError {
            id: props.id,
            class: merged_class,
            style: props.style,
            errors: props.errors,
            force_mount: props.force_mount,
            live_mode: props.live_mode,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

pub use self::{
    FieldSet as Set,
    FieldSetProps as SetProps,
    FieldLegend as Legend,
    FieldLegendProps as LegendProps,
    FieldGroup as Group,
    FieldGroupProps as GroupProps,
    Field as Root,
    FieldProps as RootProps,
    FieldContent as Content,
    FieldContentProps as ContentProps,
    FieldControl as Control,
    FieldControlProps as ControlProps,
    FieldLabel as Label,
    FieldLabelProps as LabelProps,
    FieldTitle as Title,
    FieldTitleProps as TitleProps,
    FieldDescription as Description,
    FieldDescriptionProps as DescriptionProps,
    FieldSeparator as Separator,
    FieldSeparatorProps as SeparatorProps,
    FieldError as Error,
    FieldErrorProps as ErrorProps,
    FieldOrientation as Orientation,
    FieldLegendVariant as LegendVariant,
    FieldErrorLiveMode as ErrorLiveMode,
    use_field_control as use_control,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_variants_composes_orientation_and_override() {
        let vertical = field_variants(FieldOrientation::Vertical, None);
        let vertical_tokens: Vec<&str> = vertical.split_whitespace().collect();
        assert!(vertical_tokens.contains(&"flex"));
        assert!(vertical_tokens.contains(&"flex-col"));

        let horizontal = field_variants(FieldOrientation::Horizontal, Some("tracking-wide"));
        let horizontal_tokens: Vec<&str> = horizontal.split_whitespace().collect();
        assert!(horizontal_tokens.contains(&"flex-row"));
        assert!(horizontal_tokens.contains(&"items-center"));
        assert!(horizontal_tokens.contains(&"tracking-wide"));

        let responsive = field_variants(FieldOrientation::Responsive, None);
        let responsive_tokens: Vec<&str> = responsive.split_whitespace().collect();
        assert!(responsive_tokens.contains(&"flex-col"));
        assert!(responsive_tokens.contains(&"@md/field-group:flex-row"));
    }

    #[test]
    fn field_emits_explicit_invalid_and_disabled_data_values() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Field {
                        invalid: true,
                        disabled: true,
                        orientation: FieldOrientation::Horizontal,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { div { ..attrs } }
                        }),
                        FieldLabel { "Email" }
                        FieldDescription { "We will never share your email." }
                        FieldError { errors: vec!["Required".to_string(), "Required".to_string()] }
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs.iter().any(|(k, v)| k == "data-slot" && v == "field"),
            "expected data-slot=field, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-invalid" && v == "true"),
            "expected data-invalid=true, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-disabled" && v == "true"),
            "expected data-disabled=true, got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-orientation" && v == "horizontal"),
            "expected data-orientation=horizontal, got: {attrs:?}"
        );
    }

    #[test]
    fn field_label_emits_data_disabled_pointer_events_none() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    Field {
                        disabled: true,
                        FieldLabel {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = captured.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { label { ..attrs } }
                            }),
                            "Disabled Label"
                        }
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs.iter().any(|(k, _)| k == "data-disabled"),
            "expected data-disabled on FieldLabel inside disabled Field, got: {attrs:?}"
        );
        let class_val = attrs
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let tokens: Vec<&str> = class_val.split_whitespace().collect();
        assert!(
            tokens.contains(&"data-disabled:pointer-events-none"),
            "expected data-disabled:pointer-events-none on FieldLabel, got: {class_val}"
        );
    }
}
