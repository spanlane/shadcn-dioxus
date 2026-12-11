use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Field, FieldGroup, FieldLabel, FieldOrientation};

#[component]
pub fn CheckboxBasic() -> Element {
    rsx! {
        FieldGroup { class: "mx-auto w-56",
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-basic",
                    name: "terms-checkbox-basic",
                }
                FieldLabel { r#for: "terms-checkbox-basic",
                    "Accept terms and conditions"
                }
            }
        }
    }
}
