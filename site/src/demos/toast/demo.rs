use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, ToastActionData, ToastOptions, ToastToaster, use_toast_manager,
};

#[component]
pub fn ToastDemo() -> Element {
    let manager = use_toast_manager();

    rsx! {
        ToastToaster {
            close_button: true,
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    on_click: move |_| {
                        let _ = manager.add(
                            "Scheduled: Catch up",
                            Some(ToastOptions {
                                description: Some("Friday, February 10 at 5:57 PM".to_string()),
                                action: Some(ToastActionData::new("Undo", "Undo scheduled event")),
                                ..Default::default()
                            }),
                        );
                    },
                    "Add Toast"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    on_click: move |_| {
                        let _ = manager.success(
                            "Invitation sent",
                            Some(ToastOptions {
                                description: Some(
                                    "Your teammate will receive an email shortly.".to_string(),
                                ),
                                ..Default::default()
                            }),
                        );
                    },
                    "Success"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    on_click: move |_| {
                        let _ = manager.error(
                            "Connection lost",
                            Some(ToastOptions {
                                description: Some(
                                    "Reconnecting to the realtime gateway.".to_string(),
                                ),
                                ..Default::default()
                            }),
                        );
                    },
                    "Error"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    on_click: move |_| {
                        manager.close(None);
                    },
                    "Dismiss All"
                }
            }
        }
    }
}
