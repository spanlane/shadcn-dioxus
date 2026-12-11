use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardHeader, CardTitle, Message, MessageAlign, MessageContent, MessageScroller,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
    MessageScrollerViewport,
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
        MessageScrollerProvider {
            Card { class: "mx-auto h-96 w-full max-w-sm gap-0",
                CardHeader { class: "flex-row items-center justify-between border-b py-3",
                    CardTitle { class: "text-sm", "Prepend History" }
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
                CardContent { class: "flex-1 overflow-hidden p-0",
                    MessageScroller { preserve_scroll_on_prepend: true,
                        MessageScrollerViewport {
                            MessageScrollerContent { class: "gap-3 p-4",
                                for (id, is_user, text) in messages() {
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
                        MessageScrollerButton {}
                    }
                }
            }
        }
    }
}
