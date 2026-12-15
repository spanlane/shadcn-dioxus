use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{Field, InputGroup, InputGroupAddonAlign};

#[component]
pub fn InputGroupInlineStart() -> Element {
    rsx! {
        Field::Root {
            class: "max-w-sm",
            Field::Label { r#for: "inline-start-input", "Input" }
            InputGroup::Root {
                InputGroup::Input {
                    id: "inline-start-input",
                    placeholder: "Search...",
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineStart,
                    Search { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                }
            }
            Field::Description { "Icon positioned at the start." }
        }
    }
}
