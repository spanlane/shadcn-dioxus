use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, ToastActionData, ToastOptions, use_toast_manager};

#[component]
pub fn ToastActionDemo() -> Element {
    let manager = use_toast_manager();

    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = manager.add(
                    "Event created",
                    Some(ToastOptions {
                        description: Some("Sunday, December 3 at 9:00 AM".to_string()),
                        action: Some(
                            ToastActionData::new("Undo", "Undo event creation").with_handler(
                                move || {
                                    let _ = manager.info("Event creation undone.", None);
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
