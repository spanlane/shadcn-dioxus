//! Styled HTML `<input>` component with automatic `<Field>` context integration.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Properties for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Optional explicit element `id`. Coordinates with enclosing `<Field>` labels when present.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged with the base input styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// HTML input `type` attribute (e.g. `"text"`, `"email"`, `"password"`, `"file"`).
    #[props(default, into)]
    pub r#type: Option<String>,
    /// Additional `<input>` and global HTML attributes forwarded to the rendered `<input>`.
    #[props(extends = input, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// A styled form text input that automatically binds to an enclosing `monoxus` `<Field>` context
/// when present, while working cleanly standalone.
#[component]
pub fn Input(props: InputProps) -> Element {
    let field_control = monoxus::field::use_field_control_with_id(props.id.clone());
    let mut base = field_control
        .as_ref()
        .map(|control| control.to_global_attributes())
        .unwrap_or_default();

    if field_control.is_none() {
        if let Some(id) = props.id {
            base.push(Attribute::new("id", id, None, false));
        }
    }

    base.push(Attribute::new("data-slot", "input", None, false));
    if let Some(input_type) = props.r#type {
        base.push(Attribute::new("type", input_type, None, false));
    }

    let class = cn([
        "cn-input w-full min-w-0 outline-none file:inline-flex file:border-0 file:bg-transparent file:text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
        props.class.as_deref().unwrap_or_default(),
    ]);
    base.push(Attribute::new("class", class, None, false));

    let merged = merge_props(base, props.attributes);

    rsx! {
        input { ..merged }
    }
}
