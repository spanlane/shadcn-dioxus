use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardFooter, CardHeader, CardTitle, Message, MessageAlign, MessageContent, MessageScroller,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
    MessageScrollerViewport,
};

#[component]
pub fn MessageScrollerAutoScroll() -> Element {
    let mut auto_scroll = use_signal(|| true);
    let mut items = use_signal(|| {
        vec![
            (1usize, false, "Connected to live build log stream.".to_string()),
            (2usize, false, "Compiling workspace crates (14/14)...".to_string()),
            (3usize, false, "Running integration suite...".to_string()),
            (4usize, false, "Scroll up to pause following, or click Append below.".to_string()),
        ]
    });

    let follow = auto_scroll();

    rsx! {
        MessageScrollerProvider { auto_scroll: follow,
            Card { class: "mx-auto h-88 w-full max-w-sm gap-0",
                CardHeader { class: "flex-row items-center justify-between border-b py-3",
                    CardTitle { class: "text-sm", "Live Edge Following" }
                    Button {
                        size: ButtonSize::Sm,
                        variant: if follow { ButtonVariant::Default } else { ButtonVariant::Outline },
                        on_click: move |_| auto_scroll.toggle(),
                        if follow { "auto_scroll: on" } else { "auto_scroll: off" }
                    }
                }
                CardContent { class: "flex-1 overflow-hidden p-0",
                    MessageScroller {
                        MessageScrollerViewport {
                            MessageScrollerContent { class: "gap-3 p-4",
                                for (id, is_user, text) in items() {
                                    MessageScrollerItem {
                                        key: "as-{id}",
                                        message_id: format!("as-{id}"),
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
                CardFooter { class: "justify-between border-t py-3",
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
