use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, FieldOrientation, Switch};

#[component]
pub fn SwitchDisabled() -> Element {
    rsx! {
        Field {
            orientation: FieldOrientation::Horizontal,
            disabled: true,
            class: "w-fit",
            Switch { id: "switch-disabled-unchecked", disabled: true }
            FieldLabel { r#for: "switch-disabled-unchecked", "Disabled" }
        }
    }
}
