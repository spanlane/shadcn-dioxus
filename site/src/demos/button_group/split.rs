use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{Button, ButtonGroup, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonGroupSplit() -> Element {
    rsx! {
        ButtonGroup::Root {
            Button {
                variant: ButtonVariant::Secondary,
                "Button"
            }
            ButtonGroup::Separator {}
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Icon,
                "aria-label": "Add item",
                Plus { "aria-hidden": "true" }
            }
        }
    }
}
