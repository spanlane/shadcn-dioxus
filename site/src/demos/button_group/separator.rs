use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonGroup, ButtonGroupSeparator, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonGroupSeparatorDemo() -> Element {
    rsx! {
        ButtonGroup {
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                "Copy"
            }
            ButtonGroupSeparator {}
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                "Paste"
            }
        }
    }
}
