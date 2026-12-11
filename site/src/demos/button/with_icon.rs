use dioxus::prelude::*;
use dioxus_icons::lucide::GitBranch;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonWithIcon() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            GitBranch {
                "data-icon": "inline-start",
                "aria-hidden": "true",
            }
            "New Branch"
        }
    }
}
