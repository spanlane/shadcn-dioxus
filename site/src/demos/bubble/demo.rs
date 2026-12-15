use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleVariant};

#[component]
pub fn BubbleDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble::Root { align: BubbleAlign::End,
                Bubble::Content { "Hey there! What's up?" }
            }
            Bubble::Group {
                Bubble::Root { variant: BubbleVariant::Muted,
                    Bubble::Content { "Hey! Want to see chat bubbles?" }
                }
                Bubble::Root { variant: BubbleVariant::Muted,
                    Bubble::Content {
                        "I can group messages, switch sides, and keep the whole thread easy to scan."
                    }
                    Bubble::Reactions { role: "img", "aria-label": "Reaction: thumbs up",
                        span { "👍" }
                    }
                }
            }
            Bubble::Root { align: BubbleAlign::End,
                Bubble::Content { "Sure. Hit me with your best demo." }
            }
            Bubble::Root { variant: BubbleVariant::Muted,
                Bubble::Content {
                    "Yes. You are reading a demo that is demoing itself. Very meta. Very on-brand."
                }
                Bubble::Reactions {
                    role: "img",
                    "aria-label": "Reactions: thumbs up, fire, eyes, and 2 more",
                    span { "👍" }
                    span { "🔥" }
                    span { "👀" }
                    span { "+2" }
                }
            }
        }
    }
}
