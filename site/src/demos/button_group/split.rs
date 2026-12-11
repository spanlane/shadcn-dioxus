use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{Button, ButtonGroup, ButtonGroupSeparator, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonGroupSplit() -> Element {
    rsx! {
        ButtonGroup {
            Button {
                variant: ButtonVariant::Secondary,
                "Button"
            }
            ButtonGroupSeparator {}
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Icon,
                "aria-label": "Add item",
                Plus { "aria-hidden": "true" }
            }
        }
    }
}
