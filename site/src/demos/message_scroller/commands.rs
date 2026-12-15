use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, BadgeVariant, Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, Message,
    MessageAlign, MessageScroller, ScrollBehavior, ScrollOptions, use_message_scroller,
    use_message_scroller_visibility,
};

const THREAD_ITEMS: &[(&str, bool, &str)] = &[
    ("sec-1", true, "Section 1: Architecture overview and goals."),
    (
        "sec-1-r",
        false,
        "We keep layout measurement outside reactive state so scrolling long threads stays smooth.",
    ),
    (
        "sec-2",
        true,
        "Section 2: Turn anchoring and previous-item peek.",
    ),
    (
        "sec-2-r",
        false,
        "Marking the user prompt as an anchor positions it near the top while keeping context visible above.",
    ),
    (
        "sec-3",
        true,
        "Section 3: Imperative jumps and visibility tracking.",
    ),
    (
        "sec-3-r",
        false,
        "Use `use_message_scroller()` to jump to any `message_id` and `use_message_scroller_visibility()` to highlight the active anchor.",
    ),
];

#[component]
fn JumpToolbar() -> Element {
    let scroller = use_message_scroller();
    let visibility = use_message_scroller_visibility();
    let active = visibility.current_anchor_id.as_deref().unwrap_or("none");

    rsx! {
        div { class: "flex w-full flex-wrap items-center justify-between gap-2",
            div { class: "flex items-center gap-1.5",
                for (id, label) in [("sec-1", "#1"), ("sec-2", "#2"), ("sec-3", "#3")] {
                    Button {
                        key: "{id}",
                        size: ButtonSize::Sm,
                        variant: if active == id { ButtonVariant::Default } else { ButtonVariant::Outline },
                        on_click: move |_| {
                            scroller.scroll_to_message(
                                id,
                                ScrollOptions::new().with_behavior(ScrollBehavior::Smooth),
                            );
                        },
                        "{label}"
                    }
                }
            }
            Badge { variant: BadgeVariant::Secondary, "Active: {active}" }
        }
    }
}

#[component]
pub fn MessageScrollerCommands() -> Element {
    rsx! {
        MessageScroller::Provider {
            Card::Root { class: "mx-auto h-140 w-full max-w-sm gap-0",
                Card::Header { class: "border-b py-3",
                    Card::Title { class: "text-sm", "Programmatic Navigation" }
                }
                Card::Content { class: "flex-1 overflow-hidden p-0",
                    MessageScroller::Root {
                        MessageScroller::Viewport {
                            MessageScroller::Content { class: "gap-4 p-4",
                                for (id, is_user, text) in THREAD_ITEMS {
                                    MessageScroller::Item {
                                        key: "{id}",
                                        message_id: *id,
                                        scroll_anchor: *is_user,
                                        Message::Root {
                                            align: if *is_user { MessageAlign::End } else { MessageAlign::Start },
                                            ghost_bubble: !*is_user,
                                            Message::Content {
                                                Bubble::Root {
                                                    variant: if *is_user { BubbleVariant::Muted } else { BubbleVariant::Ghost },
                                                    Bubble::Content { "{text}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        MessageScroller::Button {}
                    }
                }
                Card::Footer { class: "border-t py-3",
                    JumpToolbar {}
                }
            }
        }
    }
}
