use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, FileCode};
use shadcn_dioxus::{
    Field, FieldDescription, FieldGroup, FieldLabel, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize, InputGroupInput, InputGroupText,
    InputGroupTextarea,
};

#[component]
pub fn InputGroupBlockStart() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-sm",
            Field {
                FieldLabel { r#for: "block-start-input", "Input" }
                InputGroup {
                    has_block_addon: true,
                    InputGroupInput {
                        id: "block-start-input",
                        placeholder: "Enter your name",
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::BlockStart,
                        InputGroupText { "Full Name" }
                    }
                }
                FieldDescription { "Header positioned above the input." }
            }
            Field {
                FieldLabel { r#for: "block-start-textarea", "Textarea" }
                InputGroup {
                    has_block_addon: true,
                    has_textarea: true,
                    InputGroupTextarea {
                        id: "block-start-textarea",
                        placeholder: "println!(\"Hello, world!\");",
                        class: "font-mono text-sm",
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::BlockStart,
                        FileCode { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                        InputGroupText { class: "font-mono", "main.rs" }
                        InputGroupButton {
                            size: InputGroupButtonSize::IconXs,
                            class: "ms-auto",
                            "aria-label": "Copy",
                            Copy { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                FieldDescription { "Header positioned above the textarea." }
            }
        }
    }
}
