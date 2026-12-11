use dioxus::prelude::*;
use shadcn_dioxus::{
    ButtonVariant, Field, FieldDescription, FieldGroup, FieldLabel, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize, InputGroupInput, InputGroupText,
    InputGroupTextarea,
};

#[component]
pub fn InputGroupBlockEnd() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-sm",
            Field {
                FieldLabel { r#for: "block-end-input", "Input" }
                InputGroup {
                    has_block_addon: true,
                    InputGroupInput {
                        id: "block-end-input",
                        placeholder: "Enter amount",
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::BlockEnd,
                        InputGroupText { "USD" }
                    }
                }
                FieldDescription { "Footer positioned below the input." }
            }
            Field {
                FieldLabel { r#for: "block-end-textarea", "Textarea" }
                InputGroup {
                    has_block_addon: true,
                    has_textarea: true,
                    InputGroupTextarea {
                        id: "block-end-textarea",
                        placeholder: "Write a comment...",
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::BlockEnd,
                        InputGroupText { "0/280" }
                        InputGroupButton {
                            variant: ButtonVariant::Default,
                            size: InputGroupButtonSize::Sm,
                            class: "ms-auto",
                            "Post"
                        }
                    }
                }
                FieldDescription { "Footer positioned below the textarea." }
            }
        }
    }
}
