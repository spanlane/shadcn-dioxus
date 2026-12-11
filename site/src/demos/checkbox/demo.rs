use dioxus::prelude::*;
use shadcn_dioxus::{
    Checkbox, CheckedState, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel,
    FieldOrientation, FieldTitle, Label,
};

#[component]
pub fn CheckboxDemo() -> Element {
    rsx! {
        FieldGroup { class: "max-w-sm",
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox { id: "terms-checkbox", name: "terms-checkbox" }
                Label { r#for: "terms-checkbox", "Accept terms and conditions" }
            }
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-2",
                    name: "terms-checkbox-2",
                    default_checked: CheckedState::Checked,
                }
                FieldContent {
                    FieldLabel { r#for: "terms-checkbox-2", "Accept terms and conditions" }
                    FieldDescription {
                        "By clicking this checkbox, you agree to the terms."
                    }
                }
            }
            Field { orientation: FieldOrientation::Horizontal, disabled: true,
                Checkbox {
                    id: "toggle-checkbox",
                    name: "toggle-checkbox",
                    disabled: true,
                }
                FieldLabel { r#for: "toggle-checkbox", "Enable notifications" }
            }
            FieldLabel { has_field: true,
                Field { orientation: FieldOrientation::Horizontal,
                    Checkbox { id: "toggle-checkbox-2", name: "toggle-checkbox-2" }
                    FieldContent {
                        FieldTitle { "Enable notifications" }
                        FieldDescription {
                            "You can enable or disable notifications at any time."
                        }
                    }
                }
            }
        }
    }
}
