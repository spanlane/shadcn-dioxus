use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer, DrawerSwipeDirection};

#[component]
pub fn DrawerSwipeAreaDemo() -> Element {
    let mut area_disabled = use_signal(|| false);

    rsx! {
        div {
            class: "relative flex h-48 w-full max-w-md flex-col items-center justify-center gap-3 overflow-hidden rounded-lg border border-dashed bg-muted/20 p-6 text-center",
            Drawer::Root {
                swipe_direction: Some(DrawerSwipeDirection::Left),
                show_swipe_handle: true,
                Drawer::SwipeArea {
                    id: "drawer-swipe-area-zone",
                    disabled: area_disabled(),
                    class: "absolute inset-y-0 left-0 flex w-10 cursor-ew-resize items-center justify-center border-r border-dashed border-primary/40 bg-primary/10 text-xs text-primary data-disabled:cursor-not-allowed data-disabled:opacity-40",
                    children: Some(rsx! {
                        span {
                            class: "pointer-events-none select-none font-medium [writing-mode:vertical-rl]",
                            "Drag"
                        }
                    }),
                }
                p {
                    class: "max-w-xs text-sm text-muted-foreground",
                    "Drag rightward from the highlighted left edge strip to interactively pull open the drawer."
                }
                div {
                    class: "flex flex-wrap items-center justify-center gap-2",
                    Drawer::Trigger {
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
                    Button {
                        id: "drawer-swipe-area-toggle-disabled",
                        variant: ButtonVariant::Secondary,
                        on_click: move |_| area_disabled.toggle(),
                        if area_disabled() {
                            "Enable Swipe Area"
                        } else {
                            "Disable Swipe Area"
                        }
                    }
                }
                Drawer::Content {
                    id: "drawer-swipe-area-popup",
                    Drawer::Header {
                        Drawer::Title { "Edge Swipe Drawer" }
                        Drawer::Description {
                            "Opened via DrawerSwipeArea gesture or trigger button. Swipe left to dismiss."
                        }
                    }
                    div {
                        class: "flex-1 p-4 text-sm text-muted-foreground",
                        "DrawerSwipeArea automatically defaults its open gesture direction to the opposite of the root drawer's dismiss swipe direction."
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
        }
    }
}
