use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowUp;
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupInput, InputGroupTextarea, Spinner,
};

#[component]
pub fn SpinnerInputGroup() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            InputGroup {
                InputGroupInput {
                    placeholder: "Send a message...",
                    disabled: true,
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Spinner {}
                }
            }
            InputGroup {
                InputGroupTextarea {
                    placeholder: "Send a message...",
                    disabled: true,
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::BlockEnd,
                    Spinner {}
                    "Validating..."
                    InputGroupButton {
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
