use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, Marker, Message, MessageAlign,
    MessageScroller, Spinner,
};

const STREAM_SEGMENTS: &[&str] = &[
    "Checking edge-scroll state and current anchor position. ",
    "While you stay pinned to the bottom, auto-scroll keeps every incoming chunk in view. ",
    "If you scroll upward to inspect an earlier message, auto-scroll immediately backs off so your reading position stays fixed. ",
    "Once you tap the jump-to-end button, following resumes smoothly for any remaining tokens.",
];

#[component]
pub fn MessageScrollerStreaming() -> Element {
    let mut step = use_signal(|| 1usize);
    let current_step = step();
    let is_streaming = current_step < STREAM_SEGMENTS.len();
    let streamed_text = STREAM_SEGMENTS[..current_step].concat();

    rsx! {
        MessageScroller::Provider { auto_scroll: true,
            Card::Root { class: "mx-auto h-140 w-full max-w-sm gap-0",
                Card::Header { class: "border-b py-3",
                    Card::Title { class: "text-sm", "Streaming Follow-Output" }
                }
                Card::Content { class: "flex-1 overflow-hidden p-0",
                    MessageScroller::Root {
                        MessageScroller::Viewport {
                            MessageScroller::Content {
                                class: "gap-4 p-4",
                                "aria-busy": if is_streaming { "true" } else { "false" },
                                MessageScroller::Item { message_id: "st-1", scroll_anchor: true,
                                    Message::Root { align: MessageAlign::End,
                                        Message::Content {
                                            Bubble::Root {
                                                Bubble::Content { "How does auto-scroll behave during streaming?" }
                                            }
                                        }
                                    }
                                }
                                MessageScroller::Item { message_id: "st-2",
                                    Message::Root { ghost_bubble: true,
                                        Message::Content {
                                            if is_streaming {
                                                Marker::Root { role: "status",
                                                    Marker::Icon { Spinner {} }
                                                    Marker::Content { class: "shimmer", "Streaming response..." }
                                                }
                                            }
                                            Bubble::Root { variant: BubbleVariant::Ghost,
                                                Bubble::Content { "{streamed_text}" }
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
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        on_click: move |_| step.set(1),
                        "Reset"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        disabled: !is_streaming,
                        on_click: move |_| {
                            let next = (*step.peek() + 1).min(STREAM_SEGMENTS.len());
                            step.set(next);
                        },
                        if is_streaming { "Stream Next Chunk" } else { "Stream Complete" }
                    }
                }
            }
        }
    }
}
