use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddonAlign};

#[component]
pub fn InputGroupDemo() -> Element {
    rsx! {
        InputGroup::Root {
            class: "max-w-xs",
            InputGroup::Input { placeholder: "Search..." }
            InputGroup::Addon {
                Search { class: "size-4", "aria-hidden": "true" }
            }
            InputGroup::Addon {
                align: InputGroupAddonAlign::InlineEnd,
                "12 results"
            }
        }
    }
}
