use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant, ToastActionData, ToastOptions};

#[component]
pub fn ToastActionDemo() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = toast().add(
                    "Event created",
                    Some(ToastOptions {
                        description: Some("Sunday, December 3 at 9:00 AM".to_string()),
                        action: Some(
                            ToastActionData::new("Undo", "Undo event creation").with_handler(
                                move || {
                                    let _ = toast().info("Event creation undone.", None);
                                },
                            ),
                        ),
                        ..Default::default()
                    }),
                );
            },
            "Show Toast"
        }
    }
}
