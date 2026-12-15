use dioxus::prelude::*;
use dioxus_icons::lucide::Info;
use shadcn_dioxus::{Field, InputGroup, InputGroupAddonAlign};

#[component]
pub fn InputInputGroup() -> Element {
    rsx! {
        Field::Root {
            Field::Label { r#for: "input-group-url", "Website URL" }
            InputGroup::Root {
                InputGroup::Input {
                    id: "input-group-url",
                    placeholder: "example.com",
                }
                InputGroup::Addon {
                    InputGroup::Text { "https://" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Info { class: "size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}
