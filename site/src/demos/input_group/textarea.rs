use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, CornerDownLeft, FileCode, RefreshCw};
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupText, InputGroupTextarea,
};

#[component]
pub fn InputGroupTextareaExample() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-md gap-4",
            InputGroup {
                has_block_addon: true,
                has_textarea: true,
                InputGroupTextarea {
                    id: "textarea-code-demo",
                    placeholder: "println!(\"Hello, world!\");",
                    class: "min-h-[200px] font-mono text-sm",
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::BlockEnd,
                    class: "border-t",
                    InputGroupText { "Line 1, Column 1" }
                    InputGroupButton {
                        size: InputGroupButtonSize::Sm,
                        class: "ms-auto",
                        variant: ButtonVariant::Default,
                        "Run"
                        CornerDownLeft { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::BlockStart,
                    class: "border-b",
                    InputGroupText {
                        class: "font-mono font-medium",
                        FileCode { class: "size-4", "aria-hidden": "true" }
                        "main.rs"
                    }
                    InputGroupButton {
                        class: "ms-auto",
                        size: InputGroupButtonSize::IconXs,
                        "aria-label": "Refresh",
                        RefreshCw { class: "size-3.5", "aria-hidden": "true" }
                    }
                    InputGroupButton {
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
