use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, CornerDownLeft, FileCode, RefreshCw};
use shadcn_dioxus::{ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize};

#[component]
pub fn InputGroupTextareaExample() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-md gap-4",
            InputGroup::Root {
                has_block_addon: true,
                has_textarea: true,
                InputGroup::Textarea {
                    id: "textarea-code-demo",
                    placeholder: "println!(\"Hello, world!\");",
                    class: "min-h-[200px] font-mono text-sm",
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::BlockEnd,
                    class: "border-t",
                    InputGroup::Text { "Line 1, Column 1" }
                    InputGroup::Button {
                        size: InputGroupButtonSize::Sm,
                        class: "ms-auto",
                        variant: ButtonVariant::Default,
                        "Run"
                        CornerDownLeft { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::BlockStart,
                    class: "border-b",
                    InputGroup::Text {
                        class: "font-mono font-medium",
                        FileCode { class: "size-4", "aria-hidden": "true" }
                        "main.rs"
                    }
                    InputGroup::Button {
                        class: "ms-auto",
                        size: InputGroupButtonSize::IconXs,
                        "aria-label": "Refresh",
                        RefreshCw { class: "size-3.5", "aria-hidden": "true" }
                    }
                    InputGroup::Button {
                        variant: ButtonVariant::Ghost,
                        size: InputGroupButtonSize::IconXs,
                        "aria-label": "Copy",
                        Copy { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
        }
    }
}
