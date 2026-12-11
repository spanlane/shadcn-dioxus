use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerScrollableContent() -> Element {
    rsx! {
        Drawer {
            direction: DrawerDirection::Right,
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Scrollable Content"
                        }
                    }
                }),
            }
            DrawerContent {
                DrawerHeader {
                    DrawerTitle { "Move Goal" }
                    DrawerDescription { "Set your daily activity goal." }
                }
                div {
                    class: "no-scrollbar overflow-y-auto px-4",
                    for idx in 0..10 {
                        p {
                            key: "{idx}",
                            class: "mb-4 leading-normal style-lyra:mb-2 style-lyra:leading-relaxed",
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum."
                        }
                    }
                }
                DrawerFooter {
                    Button { "Submit" }
                    DrawerClose {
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
                }
            }
        }
    }
}
