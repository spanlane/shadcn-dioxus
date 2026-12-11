use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Input, Label, Sheet, SheetClose, SheetContent, SheetDescription,
    SheetFooter, SheetHeader, SheetTitle, SheetTrigger,
};

#[component]
pub fn SheetDemo() -> Element {
    let mut name = use_signal(|| "Pedro Duarte".to_string());
    let mut username = use_signal(|| "@peduarte".to_string());

    rsx! {
        Sheet {
            SheetTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open"
                        }
                    }
                }),
            }
            SheetContent {
                SheetHeader {
                    SheetTitle { "Edit profile" }
                    SheetDescription {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                div {
                    class: "grid flex-1 auto-rows-min gap-6 px-4",
                    div {
                        class: "grid gap-3",
                        Label { r#for: "sheet-demo-name", "Name" }
                        Input {
                            id: "sheet-demo-name",
                            value: "{name}",
                            oninput: move |evt: FormEvent| name.set(evt.value()),
                        }
                    }
                    div {
                        class: "grid gap-3",
                        Label { r#for: "sheet-demo-username", "Username" }
                        Input {
                            id: "sheet-demo-username",
                            value: "{username}",
                            oninput: move |evt: FormEvent| username.set(evt.value()),
                        }
                    }
                }
                SheetFooter {
                    SheetClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    attributes: attrs,
                                    "Save changes"
                                }
                            }
                        }),
                    }
                    SheetClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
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
