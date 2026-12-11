use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

#[component]
pub fn DialogStickyFooter() -> Element {
    rsx! {
        Dialog {
            DialogTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Sticky Footer"
                        }
                    }
                }),
            }
            DialogContent {
                DialogHeader {
                    DialogTitle { "Sticky Footer" }
                    DialogDescription {
                        "This dialog has a sticky footer that stays visible while the content scrolls."
                    }
                }
                div {
                    class: "-mx-4 no-scrollbar max-h-[50vh] overflow-y-auto px-4",
                    for idx in 0..10 {
                        p {
                            key: "{idx}",
                            class: "mb-4 leading-normal",
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum."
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
