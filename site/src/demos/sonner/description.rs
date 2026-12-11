use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastOptions, toast};
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn SonnerDescription() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            class: "w-fit",
            on_click: move |_| {
                let _ = toast::message(
                    "Event has been created",
                    Some(ToastOptions {
                        description: Some("Monday, January 3rd at 6:00pm".to_string()),
                        ..Default::default()
                    }),
                );
            },
            "Show Toast"
        }
    }
}
