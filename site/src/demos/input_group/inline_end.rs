use dioxus::prelude::*;
use dioxus_icons::lucide::EyeOff;
use shadcn_dioxus::{Field, InputGroup, InputGroupAddonAlign};

#[component]
pub fn InputGroupInlineEnd() -> Element {
    rsx! {
        Field::Root {
            class: "max-w-sm",
            Field::Label { r#for: "inline-end-input", "Input" }
            InputGroup::Root {
                InputGroup::Input {
                    id: "inline-end-input",
                    r#type: "password",
                    placeholder: "Enter password",
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    EyeOff { class: "size-4", "aria-hidden": "true" }
                }
            }
            Field::Description { "Icon positioned at the end." }
        }
    }
}
