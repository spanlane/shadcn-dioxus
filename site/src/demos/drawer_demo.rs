use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription,
    DrawerDirection, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerDemo() -> Element {
    let mut goal = use_signal(|| 350i32);

    rsx! {
        Drawer {
            direction: DrawerDirection::Bottom,
            DrawerTrigger {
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
            DrawerContent {
                div {
                    class: "mx-auto w-full max-w-sm",
                    DrawerHeader {
                        DrawerTitle { "Move Goal" }
                        DrawerDescription { "Set your daily activity goal." }
                    }
                    div {
                        class: "p-4 pb-0",
                        div {
                            class: "flex items-center justify-center space-x-2",
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                class: "h-8 w-8 shrink-0 rounded-full",
                                disabled: goal() <= 200,
                                on_click: move |_| goal.set((goal() - 10).max(200)),
                                "-"
                            }
                            div {
                                class: "flex-1 text-center",
                                div {
                                    class: "text-5xl font-bold tracking-tighter tabular-nums",
                                    "{goal}"
                                }
                                div {
                                    class: "text-xs uppercase text-muted-foreground",
                                    "Calories/day"
                                }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                class: "h-8 w-8 shrink-0 rounded-full",
                                disabled: goal() >= 400,
                                on_click: move |_| goal.set((goal() + 10).min(400)),
                                "+"
                            }
                        }
                    }
                    DrawerFooter {
                        DrawerClose {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        attributes: attrs,
                                        "Submit"
                                    }
                                }
                            }),
                        }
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
