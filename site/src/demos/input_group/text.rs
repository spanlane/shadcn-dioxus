use dioxus::prelude::*;
use shadcn_dioxus::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupInput, InputGroupText,
    InputGroupTextarea,
};

#[component]
pub fn InputGroupTextExample() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup {
                InputGroupInput { placeholder: "0.00" }
                InputGroupAddon {
                    InputGroupText { "$" }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroupText { "USD" }
                }
            }
            InputGroup {
                InputGroupInput {
                    placeholder: "example.com",
                    class: "ps-0.5!",
                }
                InputGroupAddon {
                    InputGroupText { "https://" }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroupText { ".com" }
                }
            }
            InputGroup {
                InputGroupInput { placeholder: "Enter your username" }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroupText { "@company.com" }
                }
            }
            InputGroup {
                has_block_addon: true,
                has_textarea: true,
                InputGroupTextarea { placeholder: "Enter your message" }
                InputGroupAddon {
                    align: InputGroupAddonAlign::BlockEnd,
                    InputGroupText {
                        class: "text-xs text-muted-foreground",
                        "120 characters left"
                    }
                }
            }
        }
    }
}
