use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonType, ButtonVariant, Dialog, Input, Label};

#[component]
pub fn DialogCustomCloseButton() -> Element {
    rsx! {
        Dialog::Root {
            Dialog::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Share"
                        }
                    }
                }),
            }
            Dialog::Content {
                class: "sm:max-w-md",
                Dialog::Header {
                    Dialog::Title { "Share link" }
                    Dialog::Description {
                        "Anyone who has this link will be able to view this."
                    }
                }
                div {
                    class: "flex items-center gap-2",
                    div {
                        class: "grid flex-1 gap-2",
                        Label {
                            r#for: "dialog-share-link",
                            class: "sr-only",
                            "Link"
                        }
                        Input {
                            id: "dialog-share-link",
                            value: "https://shadcn-dioxus.dev/docs/installation",
                            readonly: true,
                        }
                    }
                }
                Dialog::Footer {
                    class: "sm:justify-start",
                    Dialog::Close {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    r#type: ButtonType::Button,
                                    attributes: attrs,
                                    "Close"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
