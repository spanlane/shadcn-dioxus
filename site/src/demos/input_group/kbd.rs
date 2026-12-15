use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddonAlign, Kbd};

#[component]
pub fn InputGroupKbd() -> Element {
    rsx! {
        InputGroup::Root {
            class: "max-w-sm",
            InputGroup::Input { placeholder: "Search..." }
            InputGroup::Addon {
                Search { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
            }
            InputGroup::Addon {
                align: InputGroupAddonAlign::InlineEnd,
                Kbd::Root { "⌘K" }
            }
        }
    }
}
