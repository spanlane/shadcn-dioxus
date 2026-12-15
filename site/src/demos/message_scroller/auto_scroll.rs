use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, Message, MessageAlign,
    MessageScroller,
};

#[component]
pub fn MessageScrollerAutoScroll() -> Element {
    let mut auto_scroll = use_signal(|| true);
    let mut items = use_signal(|| {
        vec![
            (
                1usize,
                false,
                "Connected to live build log stream.".to_string(),
            ),
            (
                2usize,
                false,
                "Compiling workspace crates (14/14)...".to_string(),
            ),
            (3usize, false, "Running integration suite...".to_string()),
            (
                4usize,
                false,
                "Scroll up to pause following, or click Append below.".to_string(),
            ),
        ]
    });

    let follow = auto_scroll();

    rsx! {
        MessageScroller::Provider { auto_scroll: follow,
            Card::Root { class: "mx-auto h-88 w-full max-w-sm gap-0",
                Card::Header { class: "flex-row items-center justify-between border-b py-3",
                    Card::Title { class: "text-sm", "Live Edge Following" }
                    Button {
                        size: ButtonSize::Sm,
                        variant: if follow { ButtonVariant::Default } else { ButtonVariant::Outline },
                        on_click: move |_| auto_scroll.toggle(),
                        if follow { "auto_scroll: on" } else { "auto_scroll: off" }
                    }
                }
                Card::Content { class: "flex-1 overflow-hidden p-0",
                    MessageScroller::Root {
                        MessageScroller::Viewport {
                            MessageScroller::Content { class: "gap-3 p-4",
                                for (id, is_user, text) in items() {
                                    MessageScroller::Item {
                                        key: "as-{id}",
                                        message_id: format!("as-{id}"),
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
                Card::Footer { class: "justify-between border-t py-3",
                    span { class: "text-xs text-muted-foreground",
                        "{items.read().len()} messages"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            let next = items.peek().len() + 1;
                            items.write().push((
                                next,
                                next % 3 == 0,
                                format!("Event #{next}: streamed update appended to transcript."),
                            ));
                        },
                        "Append Message"
                    }
                }
            }
        }
    }
}
