use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ToastSimple() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = toast().add("Your message has been sent.", None);
            },
            "Show Toast"
        }
    }
}
