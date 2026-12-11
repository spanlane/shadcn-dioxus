use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardHeader, CardTitle, DefaultScrollPosition, Message, MessageAlign, MessageContent,
    MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem,
    MessageScrollerProvider, MessageScrollerViewport,
};

const SAVED_THREAD: &[(&str, bool, &str)] = &[
    ("m-1", true, "Can we audit our bundle size before the release?"),
    (
        "m-2",
        false,
        "Sure. The largest chunks are the syntax highlighting tables and the chart layout helpers.",
    ),
    ("m-3", true, "Which optimization gives the biggest win with minimal risk?"),
    (
        "m-4",
        false,
        "Fetching static markdown documents on demand instead of embedding expanded copies removes nearly 40% of the binary payload.",
    ),
    ("m-5", true, "Let's apply that and check the final release artifact."),
    (
        "m-6",
        false,
        "Done. The compressed output dropped below our target budget and cold-start hydration is noticeably faster.\n\nAll end-to-end navigation and copy-page tests are green.",
    ),
];

#[component]
pub fn MessageScrollerDefaultPosition() -> Element {
    let mut position = use_signal(|| DefaultScrollPosition::LastAnchor);
    let mut mount_nonce = use_signal(|| 0u64);

    let current = position();
    let nonce = mount_nonce();
    let options = [
        (DefaultScrollPosition::Start, "Start"),
        (DefaultScrollPosition::LastAnchor, "Last Anchor"),
        (DefaultScrollPosition::End, "End"),
    ];

    rsx! {
        div { class: "mx-auto flex w-full max-w-sm flex-col gap-3",
            div { class: "flex items-center justify-center gap-2",
                for (opt, label) in options {
                    Button {
                        key: "{opt.as_str()}",
                        size: ButtonSize::Sm,
                        variant: if current == opt { ButtonVariant::Default } else { ButtonVariant::Outline },
                        on_click: move |_| {
                            position.set(opt);
                            let next = mount_nonce.peek().wrapping_add(1);
                            mount_nonce.set(next);
                        },
                        "{label}"
                    }
                }
            }
            div { key: "{current.as_str()}-{nonce}",
                MessageScrollerProvider { default_scroll_position: Some(current),
                    Card { class: "h-80 w-full gap-0",
                        CardHeader { class: "border-b py-3",
                            CardTitle { class: "text-sm", "Saved Thread ({current.as_str()})" }
                        }
                        CardContent { class: "flex-1 overflow-hidden p-0",
                            MessageScroller {
                                MessageScrollerViewport {
                                    MessageScrollerContent { class: "gap-4 p-4",
                                        for (id, is_user, text) in SAVED_THREAD {
                                            MessageScrollerItem {
                                                key: "{id}",
                                                message_id: *id,
                                                scroll_anchor: *is_user,
                                                Message {
                                                    align: if *is_user { MessageAlign::End } else { MessageAlign::Start },
                                                    ghost_bubble: !*is_user,
                                                    MessageContent {
                                                        Bubble {
                                                            variant: if *is_user { BubbleVariant::Muted } else { BubbleVariant::Ghost },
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
    }
}
