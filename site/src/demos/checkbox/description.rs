use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldOrientation};

#[component]
pub fn CheckboxDescription() -> Element {
    rsx! {
        Field::Group { class: "mx-auto w-72",
            Field::Root { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-desc",
                    name: "terms-checkbox-desc",
                    default_checked: CheckedState::Checked,
                }
                Field::Content {
                    Field::Label { r#for: "terms-checkbox-desc",
                        "Accept terms and conditions"
                    }
                    Field::Description {
                        "By clicking this checkbox, you agree to the terms and conditions."
                    }
                }
            }
        }
    }
}
