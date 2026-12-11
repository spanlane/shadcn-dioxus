use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Field, FieldGroup, FieldLabel, FieldOrientation};

#[component]
pub fn CheckboxInvalid() -> Element {
    rsx! {
        FieldGroup { class: "mx-auto w-56",
            Field { orientation: FieldOrientation::Horizontal, invalid: true,
                Checkbox {
                    id: "terms-checkbox-invalid",
                    name: "terms-checkbox-invalid",
                    invalid: Some(true),
                }
                FieldLabel { r#for: "terms-checkbox-invalid",
                    "Accept terms and conditions"
                }
            }
        }
    }
}
