use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerNestedRoot, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerNested() -> Element {
    rsx! {
        Drawer {
            direction: DrawerDirection::Bottom,
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                div {
                    class: "mx-auto w-full max-w-sm",
                    DrawerHeader {
                        DrawerTitle { "Parent Drawer" }
                        DrawerDescription {
                            "Open a nested drawer without unmounting the parent surface."
                        }
                    }
                    DrawerFooter {
                        DrawerNestedRoot {
                            direction: DrawerDirection::Bottom,
                            DrawerTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        Button {
                                            attributes: attrs,
                                            "Open Nested Drawer"
                                        }
                                    }
                                }),
                            }
                            DrawerContent {
                                div {
                                    class: "mx-auto w-full max-w-sm",
                                    DrawerHeader {
                                        DrawerTitle { "Nested Drawer" }
                                        DrawerDescription {
                                            "The parent drawer stays mounted behind this sheet."
                                        }
                                    }
                                    DrawerFooter {
                                        DrawerClose {
                                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                                rsx! {
                                                    Button {
                                                        variant: ButtonVariant::Outline,
                                                        attributes: attrs,
                                                        "Close Nested"
                                                    }
                                                }
                                            }),
                                        }
                                    }
                                }
                            }
                        }
                        DrawerClose {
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
