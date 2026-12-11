use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{Button, ButtonGroup, ButtonSize, ButtonVariant, Input};

#[component]
pub fn ButtonGroupInput() -> Element {
    rsx! {
        ButtonGroup {
            Input { placeholder: "Search..." }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                "aria-label": "Search",
                Search { "aria-hidden": "true" }
            }
        }
    }
}
