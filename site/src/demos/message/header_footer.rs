use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Message, MessageAlign, MessageContent, MessageFooter,
    MessageHeader,
};

#[component]
pub fn MessageHeaderFooter() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Message {
                MessageContent {
                    MessageHeader { "Olivia" }
                    Bubble { variant: BubbleVariant::Muted,
                        BubbleContent { "I already checked the logs." }
                    }
                }
            }
            Message { align: MessageAlign::End, has_footer: true,
                MessageContent {
                    Bubble {
                        BubbleContent { "Send the report to the team. Ping @shadcn if you need help." }
                    }
                    MessageFooter {
                        div {
                            "Read "
                            span { class: "font-normal", "Yesterday" }
                        }
                    }
                }
            }
        }
    }
}
