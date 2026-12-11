use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastActionData, ToastOptions, toast};
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn SonnerDemo() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = toast::message(
                    "Event has been created",
                    Some(ToastOptions {
                        description: Some("Sunday, December 03, 2026 at 9:00 AM".to_string()),
                        action: Some(
                            ToastActionData::new("Undo", "Undo event creation").with_handler(
                                || {
                                    let _ = toast::info("Event creation undone", None);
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
