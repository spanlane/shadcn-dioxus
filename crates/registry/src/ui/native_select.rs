//! Styled native HTML `<select>`, `<option>`, and `<optgroup>` components with
//! automatic `<Field>` context integration and Blitz `:has()` fallback support.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::icons::ChevronDown;
use crate::utils::cn;

/// Size variants for [`NativeSelect`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeSelectSize {
    /// Standard control height (`data-size="default"`).
    #[default]
    Default,
    /// Compact control height (`data-size="sm"`).
    Sm,
}

impl NativeSelectSize {
    /// Returns the `data-size` attribute string value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

fn extract_dir_attribute(attributes: &[Attribute]) -> Option<String> {
    attributes.iter().rev().find_map(|attr| {
        if attr.name == "dir" {
            match &attr.value {
                dioxus::core::AttributeValue::Text(val) => Some(val.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

/// Computes the wrapper class list for [`NativeSelect`], emitting an explicit `"opacity-50"`
/// fallback alongside `"has-[select:disabled]:opacity-50"` when disabled for Blitz native parity.
#[must_use]
pub fn native_select_wrapper_class(disabled: bool, class: Option<&str>) -> String {
    cn([
        "cn-native-select-wrapper group/native-select relative w-fit has-[select:disabled]:opacity-50",
        if disabled { "opacity-50" } else { "" },
        class.unwrap_or_default(),
    ])
}

/// Properties for [`NativeSelect`].
#[derive(Props, Clone, PartialEq)]
pub struct NativeSelectProps {
    /// Optional explicit element `id`. Coordinates with enclosing `<Field>` labels when present.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged onto the outer wrapper `<div>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Visual size variant (`default` or `sm`).
    #[props(default)]
    pub size: NativeSelectSize,
    /// Disables the inner `<select>` and applies the Blitz-safe disabled opacity fallback on the
    /// wrapper `<div>`.
    #[props(default)]
    pub disabled: bool,
    /// Additional `<select>` and global HTML attributes forwarded to the inner `<select>`.
    #[props(extends = select, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option and optgroup children rendered inside `<select>`.
    #[props(default)]
    pub children: Element,
}

/// A styled wrapper around a native HTML `<select>` element with a trailing chevron indicator
/// and automatic `monoxus` `<Field>` context integration.
#[component]
pub fn NativeSelect(props: NativeSelectProps) -> Element {
    let field_control = monoxus::field::use_field_control_with_id(props.id.clone());
    let is_disabled = props.disabled || field_control.as_ref().is_some_and(|c| c.is_disabled());

    let mut base = field_control
        .as_ref()
        .map(|control| control.to_global_attributes())
        .unwrap_or_default();

    if field_control.is_none() {
        if let Some(id) = props.id {
            base.push(Attribute::new("id", id, None, false));
        }
    }

    let size_str = props.size.as_str();
    base.push(Attribute::new("data-slot", "native-select", None, false));
    base.push(Attribute::new("data-size", size_str, None, false));
    base.push(Attribute::new(
        "class",
        "cn-native-select outline-none disabled:pointer-events-none disabled:cursor-not-allowed",
        None,
        false,
    ));
    if is_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }

    let merged = merge_props(base, props.attributes);
    let wrapper_dir = extract_dir_attribute(&merged);
    let wrapper_class = native_select_wrapper_class(is_disabled, props.class.as_deref());
    let mut wrapper_attrs = vec![
        Attribute::new("data-slot", "native-select-wrapper", None, false),
        Attribute::new("data-size", size_str, None, false),
        Attribute::new("class", wrapper_class, None, false),
    ];
    if is_disabled {
        wrapper_attrs.push(Attribute::new("data-disabled", "true", None, false));
    }
    if let Some(dir) = wrapper_dir {
        wrapper_attrs.push(Attribute::new("dir", dir, None, false));
    }

    rsx! {
        div {
            ..wrapper_attrs,
            select {
                ..merged,
                {props.children}
            }
            ChevronDown {
                class: "cn-native-select-icon pointer-events-none absolute select-none",
                "data-slot": "native-select-icon",
            }
        }
    }
}

/// Properties for [`NativeSelectOption`].
#[derive(Props, Clone, PartialEq)]
pub struct NativeSelectOptionProps {
    /// Additional CSS classes merged with the base option styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<option>` and global HTML attributes forwarded to `<option>`.
    #[props(extends = option, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option label content.
    #[props(default)]
    pub children: Element,
}

/// A styled native `<option>` item for use inside [`NativeSelect`].
#[component]
pub fn NativeSelectOption(props: NativeSelectOptionProps) -> Element {
    let class = cn([
        "bg-[Canvas] text-[CanvasText]",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "native-select-option", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        option {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`NativeSelectOptGroup`].
#[derive(Props, Clone, PartialEq)]
pub struct NativeSelectOptGroupProps {
    /// Additional CSS classes merged with the base optgroup styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<optgroup>` and global HTML attributes forwarded to `<optgroup>`.
    #[props(extends = optgroup, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option children rendered inside `<optgroup>`.
    #[props(default)]
    pub children: Element,
}

/// A styled native `<optgroup>` container for use inside [`NativeSelect`].
#[component]
pub fn NativeSelectOptGroup(props: NativeSelectOptGroupProps) -> Element {
    let class = cn([
        "bg-[Canvas] text-[CanvasText]",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "native-select-optgroup", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        optgroup {
            ..merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_enum_defaults_and_serializes() {
        assert_eq!(NativeSelectSize::default(), NativeSelectSize::Default);
        assert_eq!(NativeSelectSize::Default.as_str(), "default");
        assert_eq!(NativeSelectSize::Sm.as_str(), "sm");
    }

    #[test]
    fn wrapper_class_emits_disabled_opacity_fallback_only_when_disabled() {
        let enabled = native_select_wrapper_class(false, None);
        let enabled_tokens: Vec<&str> = enabled.split_whitespace().collect();
        assert!(enabled_tokens.contains(&"has-[select:disabled]:opacity-50"));
        assert!(!enabled_tokens.contains(&"opacity-50"));

        let disabled = native_select_wrapper_class(true, None);
        let disabled_tokens: Vec<&str> = disabled.split_whitespace().collect();
        assert!(disabled_tokens.contains(&"has-[select:disabled]:opacity-50"));
        assert!(disabled_tokens.contains(&"opacity-50"));
    }

    #[test]
    fn wrapper_class_merges_caller_overrides() {
        let merged = native_select_wrapper_class(false, Some("w-full"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(tokens.contains(&"w-full"));
        assert!(!tokens.contains(&"w-fit"));
    }

    #[test]
    fn native_select_mirrors_dir_attribute_onto_outer_wrapper() {
        assert_eq!(extract_dir_attribute(&[]), None);
        assert_eq!(
            extract_dir_attribute(&[
                Attribute::new("dir", "ltr", None, false),
                Attribute::new("dir", "rtl", None, false),
            ]),
            Some(String::from("rtl"))
        );

        let mut dom_rtl = VirtualDom::new(|| {
            rsx! {
                NativeSelect {
                    "dir": "rtl",
                    NativeSelectOption { value: "a", "A" }
                }
            }
        });
        let mut mutations_rtl = dioxus::core::Mutations::default();
        dom_rtl.rebuild(&mut mutations_rtl);

        let dir_values: Vec<String> = mutations_rtl
            .edits
            .iter()
            .filter_map(|edit| match edit {
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "dir" => Some(val.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            dir_values,
            vec!["rtl", "rtl"],
            "expected dir=\"rtl\" on both outer wrapper <div> and inner <select>"
        );

        let mut dom_default = VirtualDom::new(|| {
            rsx! {
                NativeSelect {
                    NativeSelectOption { value: "a", "A" }
                }
            }
        });
        let mut mutations_default = dioxus::core::Mutations::default();
        dom_default.rebuild(&mut mutations_default);

        let has_dir = mutations_default.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. } if name == "dir"
            )
        });
        assert!(
            !has_dir,
            "expected no dir attribute when caller omits dir"
        );
    }
}
