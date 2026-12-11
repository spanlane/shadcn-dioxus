use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn SonnerTypes() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-2",
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast::message("Event has been created", None);
                },
                "Default"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast::success("Event has been created", None);
                },
                "Success"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast::info("Be at the area 10 minutes before the event time", None);
                },
                "Info"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast::warning("Event start time cannot be earlier than 8am", None);
                },
                "Warning"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = toast::error("Event has not been created", None);
                },
                "Error"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    spawn(async move {
                        let _ = toast::promise(
                            async {
                                futures_timer::Delay::new(std::time::Duration::from_millis(1500))
                                    .await;
                                Ok::<&str, &str>("Event")
                            },
                            "Loading...",
                            |name| format!("{name} has been created"),
                            |_| "Error".to_string(),
                        )
                        .await;
                    });
                },
                "Promise"
            }
        }
    }
}
