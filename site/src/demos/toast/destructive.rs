use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant, ToastActionData, ToastOptions, ToastPriority};

#[component]
pub fn ToastDestructive() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Destructive,
            on_click: move |_| {
                let _ = toast().error(
                    "Uh oh! Something went wrong.",
                    Some(ToastOptions {
                        description: Some("There was a problem with your request.".to_string()),
                        priority: ToastPriority::High,
                        action: Some(
                            ToastActionData::new("Try again", "Retry failed request").with_handler(
                                move || {
                                    let _ = toast().success("Request retried.", None);
                                },
                            ),
                        ),
                        ..Default::default()
                    }),
                );
            },
            "Show Destructive Toast"
        }
    }
}
