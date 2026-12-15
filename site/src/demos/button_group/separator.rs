use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonGroup, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonGroupSeparatorDemo() -> Element {
    rsx! {
        ButtonGroup::Root {
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                "Copy"
            }
            ButtonGroup::Separator {}
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                "Paste"
            }
        }
    }
}
