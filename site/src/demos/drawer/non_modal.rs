use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer, DrawerSwipeDirection};

#[component]
pub fn DrawerNonModal() -> Element {
    rsx! {
        Drawer::Root {
            modal: false,
            disable_pointer_dismissal: true,
            swipe_direction: Some(DrawerSwipeDirection::Right),
            Drawer::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Non Modal"
                        }
                    }
                }),
            }
            Drawer::Content {
                Drawer::Header {
                    Drawer::Title { "Non Modal Drawer" }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "rounded-2xl bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:h-80 group-data-[swipe-axis=y]/drawer-popup:w-full",
                    }
                }
                Drawer::Footer {
                    Drawer::Close {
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
