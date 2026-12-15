use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Switch, SwitchSize};

#[component]
pub fn SwitchSizeDemo() -> Element {
    rsx! {
        Field::Group {
            class: "w-full max-w-[10rem]",
            Field::Root {
                orientation: FieldOrientation::Horizontal,
                Switch { id: "switch-size-sm", size: SwitchSize::Sm }
                Field::Label { r#for: "switch-size-sm", "Small" }
            }
            Field::Root {
                orientation: FieldOrientation::Horizontal,
                Switch { id: "switch-size-default", size: SwitchSize::Default }
                Field::Label { r#for: "switch-size-default", "Default" }
            }
        }
    }
}
