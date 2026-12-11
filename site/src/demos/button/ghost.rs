use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ButtonGhost() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            "Ghost"
        }
    }
}
