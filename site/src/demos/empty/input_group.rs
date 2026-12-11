use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupInput, Kbd,
};

#[component]
pub fn EmptyInputGroup() -> Element {
    rsx! {
        Empty {
            EmptyHeader {
                EmptyTitle { "404 - Not Found" }
                EmptyDescription {
                    "The page you're looking for doesn't exist. Try searching for what you need below."
                }
            }
            EmptyContent {
                InputGroup {
                    class: "sm:w-3/4",
                    InputGroupInput { placeholder: "Try searching for pages..." }
                    InputGroupAddon {
                        Search { class: "size-4", "aria-hidden": "true" }
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::InlineEnd,
                        Kbd { "/" }
                    }
                }
                EmptyDescription {
                    "Need help? "
                    a { href: "#", "Contact support" }
                }
            }
        }
    }
}
