use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer};

#[component]
pub fn DrawerSwipeHandleDemo() -> Element {
    rsx! {
        Drawer::Root {
            show_swipe_handle: true,
            Drawer::Trigger {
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
            Drawer::Content {
                Drawer::Header {
                    Drawer::Title { "Drawer" }
                    Drawer::Description { "Drawer with a swipe handle." }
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
