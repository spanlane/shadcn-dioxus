use std::time::Duration;

use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn ToastPromise() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                spawn(async move {
                    let _ = toast()
                        .promise_options(
                            async {
                                futures_timer::Delay::new(Duration::from_millis(2000)).await;
                                Ok::<&str, &str>("Event")
                            },
                            "Creating event…",
                            |name| format!("{name} created."),
                            |_| "Could not create event.",
                        )
                        .await;
                });
            },
            "Create Event"
        }
    }
}
