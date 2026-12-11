use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Field, FieldGroup, FieldLabel, FieldOrientation};

#[component]
pub fn CheckboxDisabled() -> Element {
    rsx! {
        FieldGroup { class: "mx-auto w-56",
            Field { orientation: FieldOrientation::Horizontal, disabled: true,
                Checkbox {
                    id: "toggle-checkbox-disabled",
                    name: "toggle-checkbox-disabled",
                    disabled: true,
                }
                FieldLabel { r#for: "toggle-checkbox-disabled",
                    "Enable notifications"
                }
            }
        }
    }
}
