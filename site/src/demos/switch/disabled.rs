use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Switch};

#[component]
pub fn SwitchDisabled() -> Element {
    rsx! {
        Field::Root {
            orientation: FieldOrientation::Horizontal,
            disabled: true,
            class: "w-fit",
            Switch { id: "switch-disabled-unchecked", disabled: true }
            Field::Label { r#for: "switch-disabled-unchecked", "Disabled" }
        }
    }
}
