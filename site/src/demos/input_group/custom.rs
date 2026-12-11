use dioxus::prelude::*;
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
    InputGroupButtonSize,
};

#[component]
pub fn InputGroupCustom() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup {
                has_block_addon: true,
                has_textarea: true,
                textarea {
                    "data-slot": "input-group-control",
                    class: "flex field-sizing-content min-h-16 w-full resize-none rounded-md bg-transparent px-3 py-2.5 text-base transition-[color,box-shadow] outline-none md:text-sm",
                    placeholder: "Autoresize textarea...",
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::BlockEnd,
                    InputGroupButton {
                        class: "ms-auto",
                        size: InputGroupButtonSize::Sm,
                        variant: ButtonVariant::Default,
                        "Submit"
                    }
                }
            }
        }
    }
}
