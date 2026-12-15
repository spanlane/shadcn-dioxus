use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, RadioGroup};

#[component]
pub fn RadioGroupDisabled() -> Element {
    rsx! {
        RadioGroup::Root {
            default_value: "option2",
            class: "w-fit",
            Field::Root { orientation: FieldOrientation::Horizontal, disabled: true,
                RadioGroup::Item { value: "option1", id: "disabled-1", disabled: true }
                Field::Label { r#for: "disabled-1", class: "font-normal", "Disabled" }
            }
            Field::Root { orientation: FieldOrientation::Horizontal,
                RadioGroup::Item { value: "option2", id: "disabled-2" }
                Field::Label { r#for: "disabled-2", class: "font-normal", "Option 2" }
            }
            Field::Root { orientation: FieldOrientation::Horizontal,
                RadioGroup::Item { value: "option3", id: "disabled-3" }
                Field::Label { r#for: "disabled-3", class: "font-normal", "Option 3" }
            }
        }
    }
}
