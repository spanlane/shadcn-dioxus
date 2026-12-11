use dioxus::prelude::*;
use dioxus_icons::lucide::EyeOff;
use shadcn_dioxus::{
    Field, FieldDescription, FieldLabel, InputGroup, InputGroupAddon, InputGroupAddonAlign,
    InputGroupInput,
};

#[component]
pub fn InputGroupInlineEnd() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-sm",
            FieldLabel { r#for: "inline-end-input", "Input" }
            InputGroup {
                InputGroupInput {
                    id: "inline-end-input",
                    r#type: "password",
                    placeholder: "Enter password",
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    EyeOff { class: "size-4", "aria-hidden": "true" }
                }
            }
            FieldDescription { "Icon positioned at the end." }
        }
    }
}
