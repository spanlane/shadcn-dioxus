use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastOptions, ToastPosition, toast};
use shadcn_dioxus::{Button, ButtonVariant};

const POSITIONS: &[(&str, ToastPosition)] = &[
    ("Top Left", ToastPosition::TopLeft),
    ("Top Center", ToastPosition::TopCenter),
    ("Top Right", ToastPosition::TopRight),
    ("Bottom Left", ToastPosition::BottomLeft),
    ("Bottom Center", ToastPosition::BottomCenter),
    ("Bottom Right", ToastPosition::BottomRight),
];

#[component]
pub fn SonnerPosition() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap justify-center gap-2",
            for (label, pos) in POSITIONS {
                {
                    let label_text = *label;
                    let position = *pos;
                    rsx! {
                        Button {
                            key: "{label_text}",
                            variant: ButtonVariant::Outline,
                            on_click: move |_| {
                                let _ = toast::message(
                                    "Event has been created",
                                    Some(ToastOptions {
                                        position: Some(position),
                                        ..Default::default()
                                    }),
                                );
                            },
                            "{label_text}"
                        }
                    }
                }
            }
        }
    }
}
