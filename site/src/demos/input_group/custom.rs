use dioxus::prelude::*;
use shadcn_dioxus::{ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize};

#[component]
pub fn InputGroupCustom() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup::Root {
                has_block_addon: true,
                has_textarea: true,
                textarea {
                    "data-slot": "input-group-control",
                    class: "flex field-sizing-content min-h-16 w-full resize-none rounded-md bg-transparent px-3 py-2.5 text-base transition-[color,box-shadow] outline-none md:text-sm",
                    placeholder: "Autoresize textarea...",
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::BlockEnd,
                    InputGroup::Button {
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
