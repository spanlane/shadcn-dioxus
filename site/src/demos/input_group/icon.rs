use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, CreditCard, Info, Mail, Search, Star};
use shadcn_dioxus::{InputGroup, InputGroupAddonAlign};

#[component]
pub fn InputGroupIcon() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup::Root {
                InputGroup::Input { placeholder: "Search..." }
                InputGroup::Addon {
                    Search { class: "size-4", "aria-hidden": "true" }
                }
            }
            InputGroup::Root {
                InputGroup::Input { r#type: "email", placeholder: "Enter your email" }
                InputGroup::Addon {
                    Mail { class: "size-4", "aria-hidden": "true" }
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Card number" }
                InputGroup::Addon {
                    CreditCard { class: "size-4", "aria-hidden": "true" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Check { class: "size-4", "aria-hidden": "true" }
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Card number" }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Star { class: "size-4", "aria-hidden": "true" }
                    Info { class: "size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}
