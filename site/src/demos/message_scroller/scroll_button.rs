use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, BadgeVariant, Bubble, BubbleContent, BubbleVariant, ButtonDirection, Card, CardContent,
    CardHeader, CardTitle, Message, MessageAlign, MessageContent, MessageScroller,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
    MessageScrollerViewport, use_message_scroller_scrollable,
};

#[component]
fn ScrollEdgeBadges() -> Element {
    let scrollable = use_message_scroller_scrollable();
    rsx! {
        div { class: "flex items-center gap-1.5",
            Badge {
                variant: if scrollable.start { BadgeVariant::Default } else { BadgeVariant::Secondary },
                if scrollable.start { "Can scroll up" } else { "At start" }
            }
            Badge {
                variant: if scrollable.end { BadgeVariant::Default } else { BadgeVariant::Secondary },
                if scrollable.end { "Can scroll down" } else { "At end" }
            }
        }
    }
}

#[component]
pub fn MessageScrollerScrollButton() -> Element {
    let rows = (1..=10).map(|i| {
        (
            format!("sb-{i}"),
            i % 2 == 1,
            format!("Message #{i}: Scroll up or down to reveal the start and end jump buttons."),
        )
    });

    rsx! {
        MessageScrollerProvider {
            Card { class: "mx-auto h-96 w-full max-w-sm gap-0",
                CardHeader { class: "flex-row items-center justify-between gap-2 border-b py-3",
                    CardTitle { class: "text-sm", "Scroll Controls" }
                    ScrollEdgeBadges {}
                }
                CardContent { class: "flex-1 overflow-hidden p-0",
                    MessageScroller {
                        MessageScrollerButton { direction: ButtonDirection::Start }
                        MessageScrollerViewport {
                            MessageScrollerContent { class: "gap-3 p-4",
                                for (id, is_user, text) in rows {
                                    MessageScrollerItem {
                                        key: "{id}",
                                        message_id: id.clone(),
                                        Message {
                                            align: if is_user { MessageAlign::End } else { MessageAlign::Start },
                                            MessageContent {
                                                Bubble {
                                                    variant: if is_user { BubbleVariant::Default } else { BubbleVariant::Muted },
                                                    BubbleContent { "{text}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        MessageScrollerButton { direction: ButtonDirection::End }
                    }
                }
            }
        }
    }
}
