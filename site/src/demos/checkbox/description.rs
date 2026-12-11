use dioxus::prelude::*;
use shadcn_dioxus::{
    Checkbox, CheckedState, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel,
    FieldOrientation,
};

#[component]
pub fn CheckboxDescription() -> Element {
    rsx! {
        FieldGroup { class: "mx-auto w-72",
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-desc",
                    name: "terms-checkbox-desc",
                    default_checked: CheckedState::Checked,
                }
                FieldContent {
                    FieldLabel { r#for: "terms-checkbox-desc",
                        "Accept terms and conditions"
                    }
                    FieldDescription {
                        "By clicking this checkbox, you agree to the terms and conditions."
                    }
                }
            }
        }
    }
}
