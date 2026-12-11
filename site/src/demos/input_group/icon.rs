use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, CreditCard, Info, Mail, Search, Star};
use shadcn_dioxus::{InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput};

#[component]
pub fn InputGroupIcon() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup {
                InputGroupInput { placeholder: "Search..." }
                InputGroupAddon {
                    Search { class: "size-4", "aria-hidden": "true" }
                }
            }
            InputGroup {
                InputGroupInput { r#type: "email", placeholder: "Enter your email" }
                InputGroupAddon {
                    Mail { class: "size-4", "aria-hidden": "true" }
                }
            }
            InputGroup {
                InputGroupInput { placeholder: "Card number" }
                InputGroupAddon {
                    CreditCard { class: "size-4", "aria-hidden": "true" }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Check { class: "size-4", "aria-hidden": "true" }
                }
            }
            InputGroup {
                InputGroupInput { placeholder: "Card number" }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Star { class: "size-4", "aria-hidden": "true" }
                    Info { class: "size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}
