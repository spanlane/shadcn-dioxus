use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Label};

#[component]
pub fn LabelDisabled() -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox { id: "terms-disabled", disabled: true }
            Label {
                r#for: "terms-disabled",
                disabled: Some(true),
                "Accept terms and conditions"
            }
        }
    }
}
