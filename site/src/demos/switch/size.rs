use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldGroup, FieldLabel, FieldOrientation, Switch, SwitchSize};

#[component]
pub fn SwitchSizeDemo() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-[10rem]",
            Field {
                orientation: FieldOrientation::Horizontal,
                Switch { id: "switch-size-sm", size: SwitchSize::Sm }
                FieldLabel { r#for: "switch-size-sm", "Small" }
            }
            Field {
                orientation: FieldOrientation::Horizontal,
                Switch { id: "switch-size-default", size: SwitchSize::Default }
                FieldLabel { r#for: "switch-size-default", "Default" }
            }
        }
    }
}
