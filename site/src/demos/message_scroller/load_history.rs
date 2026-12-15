use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, Message, MessageAlign,
    MessageScroller,
};

#[component]
pub fn MessageScrollerLoadHistory() -> Element {
    let mut batch = use_signal(|| 0usize);
    let mut messages = use_signal(|| {
        (5..=9)
            .map(|i| {
                (
                    format!("hist-{i}"),
                    i % 2 == 1,
                    format!("Message #{i}: Current conversation message."),
                )
            })
            .collect::<Vec<_>>()
    });

    rsx! {
        MessageScroller::Provider {
            Card::Root { class: "mx-auto h-140 w-full max-w-sm gap-0",
                Card::Header { class: "flex-row items-center justify-between border-b py-3",
                    Card::Title { class: "text-sm", "Prepend History" }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        on_click: move |_| {
                            let b = *batch.peek() + 1;
                            batch.set(b);
                            let mut older = vec![
                                (
                                    format!("old-{b}-a"),
                                    true,
                                    format!("Earlier batch #{b}: First archived message."),
                                ),
                                (
                                    format!("old-{b}-b"),
                                    false,
                                    format!("Earlier batch #{b}: Second archived reply."),
                                ),
                            ];
                            older.extend(messages.read().iter().cloned());
                            messages.set(older);
                        },
                        "Load Earlier"
                    }
                }
                Card::Content { class: "flex-1 overflow-hidden p-0",
                    MessageScroller::Root { preserve_scroll_on_prepend: true,
                        MessageScroller::Viewport {
                            MessageScroller::Content { class: "gap-3 p-4",
                                for (id, is_user, text) in messages() {
                                    MessageScroller::Item {
                                        key: "{id}",
                                        message_id: id.clone(),
                                        Message::Root {
                                            align: if is_user { MessageAlign::End } else { MessageAlign::Start },
                                            Message::Content {
                                                Bubble::Root {
                                                    variant: if is_user { BubbleVariant::Default } else { BubbleVariant::Muted },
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
            }
        }
    }
}
