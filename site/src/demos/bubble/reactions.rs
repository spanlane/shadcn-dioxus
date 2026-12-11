use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleReactions, BubbleReactionsSide, BubbleVariant,
    Button, ButtonSize, ButtonVariant,
};

#[component]
pub fn BubbleReactionsDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-12 py-12",
            Bubble { variant: BubbleVariant::Muted, align: BubbleAlign::End,
                BubbleContent { "I don't need tests, I know my code works." }
                BubbleReactions {
                    align: BubbleAlign::Start,
                    role: "img",
                    "aria-label": "Reactions: thumbs up, surprised",
                    span { "👍" }
                    span { "😮" }
                }
            }
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent {
                    "Bold. Fine I'll add some tests. I'll let you know when they're done."
                }
                BubbleReactions {
                    role: "img",
                    "aria-label": "Reactions: eyes, rocket, and 2 more",
                    span { "👀" }
                    span { "🚀" }
                    span { "+2" }
                }
            }
            Bubble { variant: BubbleVariant::Default, align: BubbleAlign::End,
                BubbleContent {
                    "Tests passed on the first try. All 142 of them. Looking good!"
                }
                BubbleReactions {
                    side: BubbleReactionsSide::Top,
                    align: BubbleAlign::Start,
                    role: "img",
                    "aria-label": "Reactions: party popper, clapping hands",
                    span { "🎉" }
                    span { "👏" }
                }
            }
            Bubble { variant: BubbleVariant::Destructive,
                BubbleContent { "Are you sure I can run this command?" }
                BubbleReactions { interactive: true,
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Xs,
                        on_click: move |_| {
                            let _ = toast::success("You clicked yes, running command...", None);
                        },
                        "Yes, run it"
                    }
                }
            }
        }
    }
}
