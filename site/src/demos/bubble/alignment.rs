use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleContent, BubbleVariant};

#[component]
pub fn BubbleAlignmentDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent {
                    "This bubble is aligned to the start. This is the default alignment."
                }
            }
            Bubble { align: BubbleAlign::End,
                BubbleContent {
                    "This bubble is aligned to the end. Use this for user messages."
                }
            }
        }
    }
}
