use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{
    Field, FieldDescription, FieldLabel, InputGroup, InputGroupAddon, InputGroupAddonAlign,
    InputGroupInput,
};

#[component]
pub fn InputGroupInlineStart() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-sm",
            FieldLabel { r#for: "inline-start-input", "Input" }
            InputGroup {
                InputGroupInput {
                    id: "inline-start-input",
                    placeholder: "Search...",
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineStart,
                    Search { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                }
            }
            FieldDescription { "Icon positioned at the start." }
        }
    }
}
