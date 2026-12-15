use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleVariant, Message, MessageAlign};

#[component]
pub fn MessageHeaderFooter() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Message::Root {
                Message::Content {
                    Message::Header { "Olivia" }
                    Bubble::Root { variant: BubbleVariant::Muted,
                        Bubble::Content { "I already checked the logs." }
                    }
                }
            }
            Message::Root { align: MessageAlign::End, has_footer: true,
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Send the report to the team. Ping @shadcn if you need help." }
                    }
                    Message::Footer {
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
