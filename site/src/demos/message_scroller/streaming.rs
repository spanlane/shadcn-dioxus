use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardFooter, CardHeader, CardTitle, Marker, MarkerContent, MarkerIcon, Message, MessageAlign,
    MessageContent, MessageScroller, MessageScrollerButton, MessageScrollerContent,
    MessageScrollerItem, MessageScrollerProvider, MessageScrollerViewport, Spinner,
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
        MessageScrollerProvider { auto_scroll: true,
            Card { class: "mx-auto h-88 w-full max-w-sm gap-0",
                CardHeader { class: "border-b py-3",
                    CardTitle { class: "text-sm", "Streaming Follow-Output" }
                }
                CardContent { class: "flex-1 overflow-hidden p-0",
                    MessageScroller {
                        MessageScrollerViewport {
                            MessageScrollerContent {
                                class: "gap-4 p-4",
                                "aria-busy": if is_streaming { "true" } else { "false" },
                                MessageScrollerItem { message_id: "st-1", scroll_anchor: true,
                                    Message { align: MessageAlign::End,
                                        MessageContent {
                                            Bubble {
                                                BubbleContent { "How does auto-scroll behave during streaming?" }
                                            }
                                        }
                                    }
                                }
                                MessageScrollerItem { message_id: "st-2",
                                    Message { ghost_bubble: true,
                                        MessageContent {
                                            if is_streaming {
                                                Marker { role: "status",
                                                    MarkerIcon { Spinner {} }
                                                    MarkerContent { class: "shimmer", "Streaming response..." }
                                                }
                                            }
                                            Bubble { variant: BubbleVariant::Ghost,
                                                BubbleContent { "{streamed_text}" }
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
