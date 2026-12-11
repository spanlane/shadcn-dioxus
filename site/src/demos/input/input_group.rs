use dioxus::prelude::*;
use dioxus_icons::lucide::Info;
use shadcn_dioxus::{
    Field, FieldLabel, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput,
    InputGroupText,
};

#[component]
pub fn InputInputGroup() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldLabel { r#for: "input-group-url", "Website URL" }
            InputGroup {
                InputGroupInput {
                    id: "input-group-url",
                    placeholder: "example.com",
                }
                InputGroupAddon {
                    InputGroupText { "https://" }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Info { class: "size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}
