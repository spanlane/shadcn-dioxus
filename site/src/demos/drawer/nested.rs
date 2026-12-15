use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer, DrawerSwipeDirection, use_is_mobile};

#[component]
pub fn DrawerNested() -> Element {
    let is_mobile = use_is_mobile();
    let swipe_direction = if is_mobile() {
        DrawerSwipeDirection::Down
    } else {
        DrawerSwipeDirection::Right
    };

    rsx! {
        Drawer::Root {
            show_swipe_handle: is_mobile(),
            swipe_direction: Some(swipe_direction),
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
                    Drawer::Description {
                        "Open another drawer from the same direction."
                    }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                    }
                }
                Drawer::Footer {
                    Drawer::Root {
                        show_swipe_handle: is_mobile(),
                        swipe_direction: Some(swipe_direction),
                        Drawer::Trigger {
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
                        Drawer::Content {
                            Drawer::Header {
                                Drawer::Title { "Nested Drawer" }
                                Drawer::Description {
                                    "The parent drawer stays mounted behind this one."
                                }
                            }
                            div {
                                class: "flex-1 p-4",
                                div {
                                    class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                                }
                            }
                            Drawer::Footer {
                                Drawer::Root {
                                    show_swipe_handle: is_mobile(),
                                    swipe_direction: Some(swipe_direction),
                                    Drawer::Trigger {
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
                                    Drawer::Content {
                                        Drawer::Header {
                                            Drawer::Title { "Third Drawer" }
                                            Drawer::Description {
                                                "Two drawers are stacked behind this one."
                                            }
                                        }
                                        div {
                                            class: "flex-1 p-4",
                                            div {
                                                class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                                            }
                                        }
                                        Drawer::Footer {
                                            Drawer::Root {
                                                show_swipe_handle: is_mobile(),
                                                swipe_direction: Some(swipe_direction),
                                                Drawer::Trigger {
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
                                                Drawer::Content {
                                                    Drawer::Header {
                                                        Drawer::Title { "Fourth Drawer" }
                                                        Drawer::Description {
                                                            "This is the frontmost drawer in the stack."
                                                        }
                                                    }
                                                    div {
                                                        class: "flex-1 p-4",
                                                        div {
                                                            class: "bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:aspect-video group-data-[swipe-axis=y]/drawer-popup:w-full",
                                                        }
                                                    }
                                                    Drawer::Footer {
                                                        Drawer::Close {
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
                                            Drawer::Close {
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
                                Drawer::Close {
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
                    Drawer::Close {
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
