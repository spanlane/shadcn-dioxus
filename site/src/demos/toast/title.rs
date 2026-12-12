use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant, ToastOptions};

#[component]
pub fn ToastTitleDemo() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = toast().info(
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
