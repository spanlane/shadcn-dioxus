use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Dialog, Field, Input, Label};

#[component]
pub fn DialogDemo() -> Element {
    let mut name = use_signal(|| "Pedro Duarte".to_string());
    let mut username = use_signal(|| "@peduarte".to_string());

    rsx! {
        Dialog::Root {
            Dialog::Trigger {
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
            Dialog::Content {
                class: "sm:max-w-sm",
                Dialog::Header {
                    Dialog::Title { "Edit profile" }
                    Dialog::Description {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                Field::Group {
                    Field::Root {
                        Label { r#for: "dialog-demo-name", "Name" }
                        Input {
                            id: "dialog-demo-name",
                            value: "{name}",
                            oninput: move |evt: FormEvent| name.set(evt.value()),
                        }
                    }
                    Field::Root {
                        Label { r#for: "dialog-demo-username", "Username" }
                        Input {
                            id: "dialog-demo-username",
                            value: "{username}",
                            oninput: move |evt: FormEvent| username.set(evt.value()),
                        }
                    }
                }
                Dialog::Footer {
                    Dialog::Close {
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
                    Dialog::Close {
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
