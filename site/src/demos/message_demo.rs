use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleVariant, Message, MessageAlign, MessageAvatar,
    MessageContent, MessageFooter, MessageGroup, MessageHeader,
};

#[component]
pub fn MessageDemo() -> Element {
    rsx! {
        div {
            class: "w-full max-w-md",
            MessageGroup {
                class: "gap-4",
                Message {
                    align: MessageAlign::Start,
                    has_footer: true,
                    MessageAvatar {
                        class: "size-8 text-xs font-medium",
                        "AL"
                    }
                    MessageContent {
                        MessageHeader {
                            span { class: "text-xs font-medium", "Alex" }
                            span { class: "text-xs text-muted-foreground", "10:24 AM" }
                        }
                        Bubble {
                            variant: BubbleVariant::Muted,
                            align: BubbleAlign::Start,
                            BubbleContent {
                                "Can we ship the static primitives in Wave B1?"
                            }
                        }
                        MessageFooter {
                            span { class: "text-xs text-muted-foreground", "Delivered" }
                        }
                    }
                }
                Message {
                    align: MessageAlign::End,
                    MessageContent {
                        class: "items-end",
                        Bubble {
                            variant: BubbleVariant::Default,
                            align: BubbleAlign::End,
                            BubbleContent {
                                "Ready to go — all demos are wired up."
                            }
                        }
                    }
                }
            }
        }
    }
}
