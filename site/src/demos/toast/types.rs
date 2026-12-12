use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant, ToastOptions, ToastPriority};

#[component]
pub fn ToastTypes() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-2",
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast().add(
                        "",
                        Some(ToastOptions {
                            description: Some("Event has been created.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Default"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast().success(
                        "",
                        Some(ToastOptions {
                            description: Some("Event has been created.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Success"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast().info(
                        "",
                        Some(ToastOptions {
                            description: Some("Arrive 10 minutes before the event.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Info"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast().warning(
                        "",
                        Some(ToastOptions {
                            description: Some(
                                "The event cannot start before 8:00 AM.".to_string(),
                            ),
                            ..Default::default()
                        }),
                    );
                },
                "Warning"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast().error(
                        "",
                        Some(ToastOptions {
                            description: Some("The event could not be created.".to_string()),
                            priority: ToastPriority::High,
                            ..Default::default()
                        }),
                    );
                },
                "Error"
            }
        }
    }
}
