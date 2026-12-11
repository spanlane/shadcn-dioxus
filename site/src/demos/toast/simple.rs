use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, use_toast_manager};

#[component]
pub fn ToastSimple() -> Element {
    let manager = use_toast_manager();

    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = manager.add("Your message has been sent.", None);
            },
            "Show Toast"
        }
    }
}
