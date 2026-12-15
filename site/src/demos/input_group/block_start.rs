use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, FileCode};
use shadcn_dioxus::{Field, InputGroup, InputGroupAddonAlign, InputGroupButtonSize};

#[component]
pub fn InputGroupBlockStart() -> Element {
    rsx! {
        Field::Group {
            class: "max-w-sm",
            Field::Root {
                Field::Label { r#for: "block-start-input", "Input" }
                InputGroup::Root {
                    class: "h-auto",
                    has_block_addon: true,
                    InputGroup::Input {
                        id: "block-start-input",
                        placeholder: "Enter your name",
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::BlockStart,
                        InputGroup::Text { "Full Name" }
                    }
                }
                Field::Description { "Header positioned above the input." }
            }
            Field::Root {
                Field::Label { r#for: "block-start-textarea", "Textarea" }
                InputGroup::Root {
                    has_block_addon: true,
                    has_textarea: true,
                    InputGroup::Textarea {
                        id: "block-start-textarea",
                        placeholder: "println!(\"Hello, world!\");",
                        class: "font-mono text-sm",
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::BlockStart,
                        FileCode { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                        InputGroup::Text { class: "font-mono", "main.rs" }
                        InputGroup::Button {
                            size: InputGroupButtonSize::IconXs,
                            class: "ms-auto",
                            "aria-label": "Copy",
                            Copy { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Field::Description { "Header positioned above the textarea." }
            }
        }
    }
}
