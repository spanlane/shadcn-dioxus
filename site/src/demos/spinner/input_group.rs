use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowUp;
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, Spinner,
};

#[component]
pub fn SpinnerInputGroup() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            InputGroup::Root {
                InputGroup::Input {
                    placeholder: "Send a message...",
                    disabled: true,
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Spinner {}
                }
            }
            InputGroup::Root {
                InputGroup::Textarea {
                    placeholder: "Send a message...",
                    disabled: true,
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::BlockEnd,
                    Spinner {}
                    "Validating..."
                    InputGroup::Button {
                        class: "ms-auto",
                        variant: ButtonVariant::Default,
                        size: InputGroupButtonSize::IconXs,
                        ArrowUp { class: "size-4", "aria-hidden": "true" }
                        span { class: "sr-only", "Send" }
                    }
                }
            }
        }
    }
}
