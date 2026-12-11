use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger, Field, FieldGroup, Input, Label,
};

#[component]
pub fn DialogDemo() -> Element {
    let mut name = use_signal(|| "Pedro Duarte".to_string());
    let mut username = use_signal(|| "@peduarte".to_string());

    rsx! {
        Dialog {
            DialogTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Dialog"
                        }
                    }
                }),
            }
            DialogContent {
                class: "sm:max-w-sm",
                DialogHeader {
                    DialogTitle { "Edit profile" }
                    DialogDescription {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                FieldGroup {
                    Field {
                        Label { r#for: "dialog-demo-name", "Name" }
                        Input {
                            id: "dialog-demo-name",
                            value: "{name}",
                            oninput: move |evt: FormEvent| name.set(evt.value()),
                        }
                    }
                    Field {
                        Label { r#for: "dialog-demo-username", "Username" }
                        Input {
                            id: "dialog-demo-username",
                            value: "{username}",
                            oninput: move |evt: FormEvent| username.set(evt.value()),
                        }
                    }
                }
                DialogFooter {
                    DialogClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "Cancel"
                                }
                            }
                        }),
                    }
                    DialogClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    attributes: attrs,
                                    "Save changes"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
