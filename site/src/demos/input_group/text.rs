use dioxus::prelude::*;
use shadcn_dioxus::{InputGroup, InputGroupAddonAlign};

#[component]
pub fn InputGroupTextExample() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup::Root {
                InputGroup::Input { placeholder: "0.00" }
                InputGroup::Addon {
                    InputGroup::Text { "$" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroup::Text { "USD" }
                }
            }
            InputGroup::Root {
                InputGroup::Input {
                    placeholder: "example.com",
                    class: "ps-0.5!",
                }
                InputGroup::Addon {
                    InputGroup::Text { "https://" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroup::Text { ".com" }
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Enter your username" }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroup::Text { "@company.com" }
                }
            }
            InputGroup::Root {
                has_block_addon: true,
                has_textarea: true,
                InputGroup::Textarea { placeholder: "Enter your message" }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::BlockEnd,
                    InputGroup::Text {
                        class: "text-xs text-muted-foreground",
                        "120 characters left"
                    }
                }
            }
        }
    }
}
