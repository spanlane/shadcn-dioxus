use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput, Kbd};

#[component]
pub fn InputGroupKbd() -> Element {
    rsx! {
        InputGroup {
            class: "max-w-sm",
            InputGroupInput { placeholder: "Search..." }
            InputGroupAddon {
                Search { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
            }
            InputGroupAddon {
                align: InputGroupAddonAlign::InlineEnd,
                Kbd { "⌘K" }
            }
        }
    }
}
