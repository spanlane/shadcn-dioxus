use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleVariant, Message, MessageAlign};

#[component]
pub fn MessageVariants() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message::Root { align: MessageAlign::End,
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Summarize the latency regression from yesterday's release." }
                    }
                }
            }
            Message::Root { ghost_bubble: true, has_footer: true,
                Message::Content {
                    Message::Header { "Assistant" }
                    Bubble::Root { variant: BubbleVariant::Ghost,
                        Bubble::Content {
                            "P95 checkout latency increased by 42ms after switching the session store to synchronous writes. Switching back to batched flushes restores the baseline."
                        }
                    }
                    Message::Footer { "Generated in 1.2s" }
                }
            }
            Message::Root {
                Message::Content {
                    Bubble::Root { variant: BubbleVariant::Outline,
                        Bubble::Content { "Note: Staging metrics have already recovered." }
                    }
                }
            }
            Message::Root {
                Message::Content {
                    Bubble::Root { variant: BubbleVariant::Destructive,
                        Bubble::Content { "Unable to reach the metrics endpoint. Check your token and try again." }
                    }
                }
            }
        }
    }
}
