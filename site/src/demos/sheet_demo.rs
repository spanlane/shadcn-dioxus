use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Input, Label, Sheet, SheetClose, SheetContent,
    SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle, SheetTrigger,
};

#[component]
pub fn SheetDemo() -> Element {
    let mut side = use_signal(|| SheetSide::Right);
    let mut name = use_signal(|| "Pedro Duarte".to_string());
    let mut username = use_signal(|| "@peduarte".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            div {
                class: "flex flex-wrap items-center justify-center gap-2",
                for (label, candidate) in [
                    ("Top", SheetSide::Top),
                    ("Right", SheetSide::Right),
                    ("Bottom", SheetSide::Bottom),
                    ("Left", SheetSide::Left),
                ] {
                    Button {
                        key: "{label}",
                        size: ButtonSize::Sm,
                        variant: if side() == candidate {
                            ButtonVariant::Default
                        } else {
                            ButtonVariant::Outline
                        },
                        on_click: move |_evt: MouseEvent| side.set(candidate),
                        "{label}"
                    }
                }
            }
            Sheet {
                SheetTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "Open Sheet"
                            }
                        }
                    }),
                }
                SheetContent {
                    side: side(),
                    SheetHeader {
                        SheetTitle { "Edit profile" }
                        SheetDescription {
                            "Make changes to your profile here. Click save when you're done."
                        }
                    }
                    div {
                        class: "grid flex-1 auto-rows-min gap-4 px-4 py-2",
                        div {
                            class: "grid gap-2",
                            Label { r#for: "sheet-demo-name", "Name" }
                            Input {
                                id: "sheet-demo-name",
                                value: "{name}",
                                oninput: move |evt: FormEvent| name.set(evt.value()),
                            }
                        }
                        div {
                            class: "grid gap-2",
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
}
