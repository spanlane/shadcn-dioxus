use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleVariant};

#[component]
pub fn BubbleGroupDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble::Root { variant: BubbleVariant::Muted,
                Bubble::Content { "Can you tell me what's the issue?" }
            }
            Bubble::Group {
                Bubble::Root { align: BubbleAlign::End,
                    Bubble::Content { "You tell me!" }
                }
                Bubble::Root { align: BubbleAlign::End,
                    Bubble::Content { "It worked yesterday. You broke it!" }
                }
                Bubble::Root { align: BubbleAlign::End,
                    Bubble::Content { "Find the bug and fix it." }
                    Bubble::Reactions {
                        align: BubbleAlign::Start,
                        role: "img",
                        "aria-label": "Reaction: eyes",
                        span { "👀" }
                    }
                }
            }
            Bubble::Root { variant: BubbleVariant::Muted,
                Bubble::Content {
                    "Want me to diff yesterday's you against today's you? It's a bit embarrassing."
                }
            }
        }
    }
}
