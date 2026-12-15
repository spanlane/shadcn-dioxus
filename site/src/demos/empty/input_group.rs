use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{Empty, InputGroup, InputGroupAddonAlign, Kbd};

#[component]
pub fn EmptyInputGroup() -> Element {
    rsx! {
        Empty::Root {
            Empty::Header {
                Empty::Title { "404 - Not Found" }
                Empty::Description {
                    "The page you're looking for doesn't exist. Try searching for what you need below."
                }
            }
            Empty::Content {
                InputGroup::Root {
                    class: "sm:w-3/4",
                    InputGroup::Input { placeholder: "Try searching for pages..." }
                    InputGroup::Addon {
                        Search { class: "size-4", "aria-hidden": "true" }
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::InlineEnd,
                        Kbd::Root { "/" }
                    }
                }
                Empty::Description {
                    "Need help? "
                    a { href: "#", "Contact support" }
                }
            }
        }
    }
}
