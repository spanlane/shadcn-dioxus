use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Field, FieldOrientation};

#[component]
pub fn CheckboxBasic() -> Element {
    rsx! {
        Field::Group { class: "mx-auto w-56",
            Field::Root { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-basic",
                    name: "terms-checkbox-basic",
                }
                Field::Label { r#for: "terms-checkbox-basic",
                    "Accept terms and conditions"
                }
            }
        }
    }
}
