use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter,
    DrawerHeader, DrawerSwipeDirection, DrawerTitle, DrawerTrigger, use_is_mobile,
};

#[component]
pub fn DrawerNested() -> Element {
    let is_mobile = use_is_mobile();
    let swipe_direction = if is_mobile() {
        DrawerSwipeDirection::Down
    } else {
        DrawerSwipeDirection::Right
    };

    rsx! {
        Drawer {
            show_swipe_handle: is_mobile(),
            swipe_direction: Some(swipe_direction),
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
                    DrawerDescription {
                        "Open another drawer from the same direction."
                    }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                    }
                }
                DrawerFooter {
                    Drawer {
                        show_swipe_handle: is_mobile(),
                        swipe_direction: Some(swipe_direction),
                        DrawerTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        "Open Nested Drawer"
                                    }
                                }
                            }),
                        }
                        DrawerContent {
                            DrawerHeader {
                                DrawerTitle { "Nested Drawer" }
                                DrawerDescription {
                                    "The parent drawer stays mounted behind this one."
                                }
                            }
                            div {
                                class: "flex-1 p-4",
                                div {
                                    class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                                }
                            }
                            DrawerFooter {
                                Drawer {
                                    show_swipe_handle: is_mobile(),
                                    swipe_direction: Some(swipe_direction),
                                    DrawerTrigger {
                                        child: Callback::new(move |attrs: Vec<Attribute>| {
                                            rsx! {
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    attributes: attrs,
                                                    "Open Third Drawer"
                                                }
                                            }
                                        }),
                                    }
                                    DrawerContent {
                                        DrawerHeader {
                                            DrawerTitle { "Third Drawer" }
                                            DrawerDescription {
                                                "Two drawers are stacked behind this one."
                                            }
                                        }
                                        div {
                                            class: "flex-1 p-4",
                                            div {
                                                class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                                            }
                                        }
                                        DrawerFooter {
                                            Drawer {
                                                show_swipe_handle: is_mobile(),
                                                swipe_direction: Some(swipe_direction),
                                                DrawerTrigger {
                                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                                        rsx! {
                                                            Button {
                                                                variant: ButtonVariant::Outline,
                                                                attributes: attrs,
                                                                "Open Fourth Drawer"
                                                            }
                                                        }
                                                    }),
                                                }
                                                DrawerContent {
                                                    DrawerHeader {
                                                        DrawerTitle { "Fourth Drawer" }
                                                        DrawerDescription {
                                                            "This is the frontmost drawer in the stack."
                                                        }
                                                    }
                                                    div {
                                                        class: "flex-1 p-4",
                                                        div {
                                                            class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                                                        }
                                                    }
                                                    DrawerFooter {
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
