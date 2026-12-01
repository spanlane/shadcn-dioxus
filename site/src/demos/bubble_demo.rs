use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactions, BubbleReactionsSide,
    BubbleVariant,
};

#[component]
pub fn BubbleDemo() -> Element {
    rsx! {
        div {
            class: "w-full max-w-md",
            BubbleGroup {
                class: "gap-4",
                Bubble {
                    variant: BubbleVariant::Muted,
                    align: BubbleAlign::Start,
                    BubbleContent {
                        "Hey! Did you get a chance to review the Wave B1 primitives?"
                    }
                }
                Bubble {
                    variant: BubbleVariant::Default,
                    align: BubbleAlign::End,
                    class: "self-end",
                    BubbleContent {
                        "Yes, all 21 components compile cleanly across Web and Blitz."
                    }
                    BubbleReactions {
                        side: BubbleReactionsSide::Bottom,
                        align: BubbleAlign::End,
                        span { class: "text-xs", "+1" }
                    }
                }
            }
        }
    }
}
