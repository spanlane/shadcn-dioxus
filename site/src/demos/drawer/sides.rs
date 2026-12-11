use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

const DRAWER_SIDES: &[(DrawerDirection, &str)] = &[
    (DrawerDirection::Top, "top"),
    (DrawerDirection::Right, "right"),
    (DrawerDirection::Bottom, "bottom"),
    (DrawerDirection::Left, "left"),
];

#[component]
pub fn DrawerSides() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap gap-2",
            for (side, label) in DRAWER_SIDES.iter().copied() {
                Drawer {
                    key: "{label}",
                    direction: side,
                    DrawerTrigger {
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
                    DrawerContent {
                        class: "data-[vaul-drawer-direction=bottom]:max-h-[50vh] data-[vaul-drawer-direction=top]:max-h-[50vh]",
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
    }
}
