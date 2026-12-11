use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, FieldOrientation, RadioGroup, RadioGroupItem};

#[component]
pub fn RadioGroupDisabled() -> Element {
    rsx! {
        RadioGroup {
            default_value: "option2",
            class: "w-fit",
            Field { orientation: FieldOrientation::Horizontal, disabled: true,
                RadioGroupItem { value: "option1", id: "disabled-1", disabled: true }
                FieldLabel { r#for: "disabled-1", class: "font-normal", "Disabled" }
            }
            Field { orientation: FieldOrientation::Horizontal,
                RadioGroupItem { value: "option2", id: "disabled-2" }
                FieldLabel { r#for: "disabled-2", class: "font-normal", "Option 2" }
            }
            Field { orientation: FieldOrientation::Horizontal,
                RadioGroupItem { value: "option3", id: "disabled-3" }
                FieldLabel { r#for: "disabled-3", class: "font-normal", "Option 3" }
            }
        }
    }
}
