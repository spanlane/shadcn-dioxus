use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer, DrawerDirection};

#[component]
pub fn DrawerScrollableContent() -> Element {
    rsx! {
        Drawer::Root {
            direction: DrawerDirection::Right,
            Drawer::Trigger {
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
            Drawer::Content {
                Drawer::Header {
                    Drawer::Title { "Move Goal" }
                    Drawer::Description { "Set your daily activity goal." }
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
                Drawer::Footer {
                    Button { "Submit" }
                    Drawer::Close {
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
