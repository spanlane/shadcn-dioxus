use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ButtonDestructive() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Destructive,
            "Destructive"
        }
    }
}
