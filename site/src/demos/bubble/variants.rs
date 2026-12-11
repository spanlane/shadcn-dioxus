use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleContent, BubbleReactions, BubbleVariant};

#[component]
pub fn BubbleVariantsDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-12 py-12",
            Bubble {
                BubbleContent { "This is the default primary bubble." }
            }
            Bubble { variant: BubbleVariant::Secondary, align: BubbleAlign::End,
                BubbleContent { "This is the secondary variant." }
            }
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent {
                    "This one is muted. It uses a lower emphasis color for the chat bubble."
                }
                BubbleReactions { role: "img", "aria-label": "Reaction: thumbs up",
                    span { "👍" }
                }
            }
            Bubble { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                BubbleContent {
                    "This one is tinted. The tint is a softer color derived from the primary color."
                }
            }
            Bubble { variant: BubbleVariant::Outline,
                BubbleContent { "We can also use an outlined variant." }
            }
            Bubble { variant: BubbleVariant::Destructive, align: BubbleAlign::End,
                BubbleContent { "Or a destructive variant with a reaction." }
                BubbleReactions { role: "img", "aria-label": "Reaction: fire",
                    span { "🔥" }
                }
            }
            Bubble { variant: BubbleVariant::Ghost,
                BubbleContent { class: "space-y-3",
                    p {
                        "Ghost bubbles work for assistant text, "
                        strong { "formatted prose" }
                        ", and other content that should not be framed."
                    }
                    p {
                        "This works well for assistant messages that span the full container width. You can also render inline "
                        code { class: "rounded bg-muted px-1 py-0.5 font-mono text-xs", "code" }
                        " inside it."
                    }
                    p { "Ghost bubbles remove the max-width constraint so long replies stay easy to read." }
                }
            }
        }
    }
}
