use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription,
    DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Input, Label,
};

#[component]
pub fn DialogCustomCloseButton() -> Element {
    rsx! {
        Dialog {
            DialogTrigger {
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
            DialogContent {
                class: "sm:max-w-md",
                DialogHeader {
                    DialogTitle { "Share link" }
                    DialogDescription {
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
                DialogFooter {
                    class: "sm:justify-start",
                    DialogClose {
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
