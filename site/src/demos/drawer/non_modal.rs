use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerNonModal() -> Element {
    rsx! {
        Drawer {
            modal: false,
            direction: DrawerDirection::Right,
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Non-Modal Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                DrawerHeader {
                    DrawerTitle { "Non-Modal Drawer" }
                    DrawerDescription {
                        "Background page content remains interactive while this drawer is open."
                    }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "flex h-40 items-center justify-center rounded-xl border border-dashed text-sm text-muted-foreground",
                        "Inspector panel content"
                    }
                }
                DrawerFooter {
                    DrawerClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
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
