use dioxus::prelude::*;
use shadcn_dioxus::{ButtonVariant, Field, InputGroup, InputGroupAddonAlign, InputGroupButtonSize};

#[component]
pub fn InputGroupBlockEnd() -> Element {
    rsx! {
        Field::Group {
            class: "max-w-sm",
            Field::Root {
                Field::Label { r#for: "block-end-input", "Input" }
                InputGroup::Root {
                    class: "h-auto",
                    has_block_addon: true,
                    InputGroup::Input {
                        id: "block-end-input",
                        placeholder: "Enter amount",
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::BlockEnd,
                        InputGroup::Text { "USD" }
                    }
                }
                Field::Description { "Footer positioned below the input." }
            }
            Field::Root {
                Field::Label { r#for: "block-end-textarea", "Textarea" }
                InputGroup::Root {
                    has_block_addon: true,
                    has_textarea: true,
                    InputGroup::Textarea {
                        id: "block-end-textarea",
                        placeholder: "Write a comment...",
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::BlockEnd,
                        InputGroup::Text { "0/280" }
                        InputGroup::Button {
                            variant: ButtonVariant::Default,
                            size: InputGroupButtonSize::Sm,
                            class: "ms-auto",
                            "Post"
                        }
                    }
                }
                Field::Description { "Footer positioned below the textarea." }
            }
        }
    }
}
