use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Field, FieldOrientation};

#[component]
pub fn CheckboxInvalid() -> Element {
    rsx! {
        Field::Group { class: "mx-auto w-56",
            Field::Root { orientation: FieldOrientation::Horizontal, invalid: true,
                Checkbox {
                    id: "terms-checkbox-invalid",
                    name: "terms-checkbox-invalid",
                    invalid: Some(true),
                }
                Field::Label { r#for: "terms-checkbox-invalid",
                    "Accept terms and conditions"
                }
            }
        }
    }
}
