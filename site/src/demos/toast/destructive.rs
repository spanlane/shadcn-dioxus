use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, ToastActionData, ToastOptions, use_toast_manager};

#[component]
pub fn ToastDestructive() -> Element {
    let manager = use_toast_manager();

    rsx! {
        Button {
            variant: ButtonVariant::Destructive,
            on_click: move |_| {
                let _ = manager.error(
                    "Uh oh! Something went wrong.",
                    Some(ToastOptions {
                        description: Some("There was a problem with your request.".to_string()),
                        action: Some(
                            ToastActionData::new("Try again", "Retry failed request").with_handler(
                                move || {
                                    let _ = manager.success("Request retried.", None);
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
