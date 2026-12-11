use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ButtonSecondary() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Secondary,
            "Secondary"
        }
    }
}
