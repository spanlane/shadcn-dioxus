use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer, DrawerSwipeDirection};

const DRAWER_SIDES: &[(DrawerSwipeDirection, &str)] = &[
    (DrawerSwipeDirection::Up, "top"),
    (DrawerSwipeDirection::Right, "right"),
    (DrawerSwipeDirection::Down, "bottom"),
    (DrawerSwipeDirection::Left, "left"),
];

#[component]
pub fn DrawerSides() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-2",
            for (swipe_dir, label) in DRAWER_SIDES.iter().copied() {
                Drawer::Root {
                    key: "{label}",
                    swipe_direction: Some(swipe_dir),
                    Drawer::Trigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    class: "capitalize",
                                    attributes: attrs,
                                    "{label}"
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
                            class: "flex-1 p-4",
                            div { class: "size-full rounded-2xl bg-muted" }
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
    }
}
