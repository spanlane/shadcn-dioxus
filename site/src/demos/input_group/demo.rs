use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput};

#[component]
pub fn InputGroupDemo() -> Element {
    rsx! {
        InputGroup {
            class: "max-w-xs",
            InputGroupInput { placeholder: "Search..." }
            InputGroupAddon {
                Search { class: "size-4", "aria-hidden": "true" }
            }
            InputGroupAddon {
                align: InputGroupAddonAlign::InlineEnd,
                "12 results"
            }
        }
    }
}
