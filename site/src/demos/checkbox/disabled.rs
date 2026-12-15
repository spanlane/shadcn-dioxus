use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Field, FieldOrientation};

#[component]
pub fn CheckboxDisabled() -> Element {
    rsx! {
        Field::Group { class: "mx-auto w-56",
            Field::Root { orientation: FieldOrientation::Horizontal, disabled: true,
                Checkbox {
                    id: "toggle-checkbox-disabled",
                    name: "toggle-checkbox-disabled",
                    disabled: true,
                }
                Field::Label { r#for: "toggle-checkbox-disabled",
                    "Enable notifications"
                }
            }
        }
    }
}
