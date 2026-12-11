use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Message, MessageAlign, MessageContent, MessageFooter,
    MessageHeader,
};

#[component]
pub fn MessageVariants() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message { align: MessageAlign::End,
                MessageContent {
                    Bubble {
                        BubbleContent { "Summarize the latency regression from yesterday's release." }
                    }
                }
            }
            Message { ghost_bubble: true, has_footer: true,
                MessageContent {
                    MessageHeader { "Assistant" }
                    Bubble { variant: BubbleVariant::Ghost,
                        BubbleContent {
                            "P95 checkout latency increased by 42ms after switching the session store to synchronous writes. Switching back to batched flushes restores the baseline."
                        }
                    }
                    MessageFooter { "Generated in 1.2s" }
                }
            }
            Message {
                MessageContent {
                    Bubble { variant: BubbleVariant::Outline,
                        BubbleContent { "Note: Staging metrics have already recovered." }
                    }
                }
            }
            Message {
                MessageContent {
                    Bubble { variant: BubbleVariant::Destructive,
                        BubbleContent { "Unable to reach the metrics endpoint. Check your token and try again." }
                    }
                }
            }
        }
    }
}
