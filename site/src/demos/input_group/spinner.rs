use dioxus::prelude::*;
use dioxus_icons::lucide::Loader;
use shadcn_dioxus::{InputGroup, InputGroupAddonAlign, Spinner};

#[component]
pub fn InputGroupSpinner() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-4",
            InputGroup::Root {
                InputGroup::Input { placeholder: "Searching..." }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Spinner {}
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Processing..." }
                InputGroup::Addon {
                    Spinner {}
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Saving changes..." }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroup::Text { "Saving..." }
                    Spinner {}
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Refreshing data..." }
                InputGroup::Addon {
                    Loader { class: "size-4 animate-spin", "aria-hidden": "true" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroup::Text {
                        class: "text-muted-foreground",
                        "Please wait..."
                    }
                }
            }
        }
    }
}
