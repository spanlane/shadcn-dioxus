use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactions, BubbleVariant,
};

#[component]
pub fn BubbleGroupDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent { "Can you tell me what's the issue?" }
            }
            BubbleGroup {
                Bubble { align: BubbleAlign::End,
                    BubbleContent { "You tell me!" }
                }
                Bubble { align: BubbleAlign::End,
                    BubbleContent { "It worked yesterday. You broke it!" }
                }
                Bubble { align: BubbleAlign::End,
                    BubbleContent { "Find the bug and fix it." }
                    BubbleReactions {
                        align: BubbleAlign::Start,
                        role: "img",
                        "aria-label": "Reaction: eyes",
                        span { "👀" }
                    }
                }
            }
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent {
                    "Want me to diff yesterday's you against today's you? It's a bit embarrassing."
                }
            }
        }
    }
}
