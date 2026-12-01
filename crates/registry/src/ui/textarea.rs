//! Styled HTML `<textarea>` component with automatic `<Field>` context integration
//! and Blitz dual-host sizing parity.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Properties for [`Textarea`].
#[derive(Props, Clone, PartialEq)]
pub struct TextareaProps {
    /// Optional explicit element `id`. Coordinates with enclosing `<Field>` labels when present.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged with the base textarea styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Explicit visible text rows (useful for deterministic sizing on Blitz native where
    /// CSS `field-sizing: content` is not yet supported).
    #[props(default)]
    pub rows: Option<u32>,
    /// Additional `<textarea>` and global HTML attributes forwarded to the rendered `<textarea>`.
    #[props(extends = textarea, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// A styled multi-line text input that automatically binds to an enclosing `monoxus` `<Field>`
/// context when present, includes `min-h-16` alongside `field-sizing-content`, and forwards
/// explicit `rows` for dual-host Web + Blitz parity.
#[component]
pub fn Textarea(props: TextareaProps) -> Element {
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

    base.push(Attribute::new("data-slot", "textarea", None, false));
    if let Some(rows) = props.rows {
        base.push(Attribute::new("rows", rows.to_string(), None, false));
    }

    let class = cn([
        "cn-textarea flex field-sizing-content min-h-16 w-full outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50",
        props.class.as_deref().unwrap_or_default(),
    ]);
    base.push(Attribute::new("class", class, None, false));

    let merged = merge_props(base, props.attributes);

    rsx! {
        textarea { ..merged }
    }
}
