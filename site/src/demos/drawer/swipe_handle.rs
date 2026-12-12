use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter,
    DrawerHeader, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerSwipeHandleDemo() -> Element {
    rsx! {
        Drawer {
            show_swipe_handle: true,
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Secondary,
                            attributes: attrs,
                            "Open Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                DrawerHeader {
                    DrawerTitle { "Drawer" }
                    DrawerDescription { "Drawer with a swipe handle." }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "rounded-2xl bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:h-80 group-data-[swipe-axis=y]/drawer-popup:w-full",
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
