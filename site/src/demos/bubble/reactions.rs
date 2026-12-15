use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleReactionsSide, BubbleVariant, Button, ButtonSize, ButtonVariant,
};

#[component]
pub fn BubbleReactionsDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-12 py-12",
            Bubble::Root { variant: BubbleVariant::Muted, align: BubbleAlign::End,
                Bubble::Content { "I don't need tests, I know my code works." }
                Bubble::Reactions {
                    align: BubbleAlign::Start,
                    role: "img",
                    "aria-label": "Reactions: thumbs up, surprised",
                    span { "👍" }
                    span { "😮" }
                }
            }
            Bubble::Root { variant: BubbleVariant::Muted,
                Bubble::Content {
                    "Bold. Fine I'll add some tests. I'll let you know when they're done."
                }
                Bubble::Reactions {
                    role: "img",
                    "aria-label": "Reactions: eyes, rocket, and 2 more",
                    span { "👀" }
                    span { "🚀" }
                    span { "+2" }
                }
            }
            Bubble::Root { variant: BubbleVariant::Default, align: BubbleAlign::End,
                Bubble::Content {
                    "Tests passed on the first try. All 142 of them. Looking good!"
                }
                Bubble::Reactions {
                    side: BubbleReactionsSide::Top,
                    align: BubbleAlign::Start,
                    role: "img",
                    "aria-label": "Reactions: party popper, clapping hands",
                    span { "🎉" }
                    span { "👏" }
                }
            }
            Bubble::Root { variant: BubbleVariant::Destructive,
                Bubble::Content { "Are you sure I can run this command?" }
                Bubble::Reactions { interactive: true,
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
