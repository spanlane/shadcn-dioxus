use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput, Kbd};

#[component]
pub fn KbdInputGroup() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-xs flex-col gap-6",
            InputGroup {
                InputGroupInput { placeholder: "Search..." }
                InputGroupAddon {
                    Search { class: "size-4", "aria-hidden": "true" }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Kbd { "⌘" }
                    Kbd { "K" }
                }
            }
        }
    }
}
