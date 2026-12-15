use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddonAlign, Kbd};

#[component]
pub fn KbdInputGroup() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-xs flex-col gap-6",
            InputGroup::Root {
                InputGroup::Input { placeholder: "Search..." }
                InputGroup::Addon {
                    Search { class: "size-4", "aria-hidden": "true" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Kbd::Root { "⌘" }
                    Kbd::Root { "K" }
                }
            }
        }
    }
}
