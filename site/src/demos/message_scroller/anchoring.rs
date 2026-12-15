use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, Message, MessageAlign,
    MessageScroller,
};

#[derive(Clone, PartialEq)]
struct TurnMessage {
    id: String,
    is_user: bool,
    text: String,
}

const INITIAL_TURNS: &[(&str, bool, &str)] = &[
    (
        "a-1",
        true,
        "How does turn anchoring keep new exchanges readable?",
    ),
    (
        "a-2",
        false,
        "Mark the starting row of a turn with `scroll_anchor: true`. When appended, it moves near the top of the viewport with a small peek of the prior exchange still visible above it.",
    ),
];

#[component]
pub fn MessageScrollerAnchoring() -> Element {
    let mut messages = use_signal(|| {
        INITIAL_TURNS
            .iter()
            .map(|(id, is_user, text)| TurnMessage {
                id: (*id).to_string(),
                is_user: *is_user,
                text: (*text).to_string(),
            })
            .collect::<Vec<_>>()
    });
    let mut anchor_user = use_signal(|| true);
    let mut turn_counter = use_signal(|| 2usize);

    let is_user_anchor = anchor_user();

    rsx! {
        MessageScroller::Provider { scroll_previous_item_peek: Some(48.0),
            Card::Root { class: "mx-auto h-140 w-full max-w-sm gap-0",
                Card::Header { class: "flex-row items-center justify-between border-b py-3",
                    Card::Title { class: "text-sm", "Turn Anchoring" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: move |_| anchor_user.toggle(),
                        if is_user_anchor { "Anchor: User" } else { "Anchor: Assistant" }
                    }
                }
                Card::Content { class: "flex-1 overflow-hidden p-0",
                    MessageScroller::Root {
                        MessageScroller::Viewport {
                            MessageScroller::Content { class: "gap-4 p-4",
                                for msg in messages() {
                                    MessageScroller::Item {
                                        key: "{msg.id}",
                                        message_id: msg.id.clone(),
                                        scroll_anchor: msg.is_user == is_user_anchor,
                                        Message::Root {
                                            align: if msg.is_user { MessageAlign::End } else { MessageAlign::Start },
                                            ghost_bubble: !msg.is_user,
                                            Message::Content {
                                                Bubble::Root {
                                                    variant: if msg.is_user { BubbleVariant::Muted } else { BubbleVariant::Ghost },
                                                    Bubble::Content { "{msg.text}" }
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
                Card::Footer { class: "justify-between border-t py-3",
                    span { class: "text-xs text-muted-foreground",
                        "Appends a user prompt and reply."
                    }
                    Button {
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            let n = *turn_counter.peek();
                            turn_counter.set(n + 1);
                            let mut list = messages.write();
                            list.push(TurnMessage {
                                id: format!("turn-{n}-u"),
                                is_user: true,
                                text: format!("Turn #{n}: Can we keep the prompt visible while reading the reply?"),
                            });
                            list.push(TurnMessage {
                                id: format!("turn-{n}-a"),
                                is_user: false,
                                text: format!(
                                    "Reply #{n}: Because this row follows the anchor, it grows into the viewport below the anchor without pushing the prompt out of view."
                                ),
                            });
                        },
                        "Add Turn"
                    }
                }
            }
        }
    }
}
