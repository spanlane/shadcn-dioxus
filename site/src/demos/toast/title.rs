use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, ToastOptions, use_toast_manager};

#[component]
pub fn ToastTitleDemo() -> Element {
    let manager = use_toast_manager();

    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = manager.info(
                    "Uh oh! Something went wrong.",
                    Some(ToastOptions {
                        description: Some("There was a problem with your request.".to_string()),
                        ..Default::default()
                    }),
                );
            },
            "Show Toast"
        }
    }
}
