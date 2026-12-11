use dioxus::prelude::*;
use dioxus_icons::lucide::Loader;
use shadcn_dioxus::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput, InputGroupText, Spinner,
};

#[component]
pub fn InputGroupSpinner() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-4",
            InputGroup {
                InputGroupInput { placeholder: "Searching..." }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Spinner {}
                }
            }
            InputGroup {
                InputGroupInput { placeholder: "Processing..." }
                InputGroupAddon {
                    Spinner {}
                }
            }
            InputGroup {
                InputGroupInput { placeholder: "Saving changes..." }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroupText { "Saving..." }
                    Spinner {}
                }
            }
            InputGroup {
                InputGroupInput { placeholder: "Refreshing data..." }
                InputGroupAddon {
                    Loader { class: "size-4 animate-spin", "aria-hidden": "true" }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroupText {
                        class: "text-muted-foreground",
                        "Please wait..."
                    }
                }
            }
        }
    }
}
