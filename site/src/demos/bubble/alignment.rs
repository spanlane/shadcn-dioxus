use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleVariant};

#[component]
pub fn BubbleAlignmentDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble::Root { variant: BubbleVariant::Muted,
                Bubble::Content {
                    "This bubble is aligned to the start. This is the default alignment."
                }
            }
            Bubble::Root { align: BubbleAlign::End,
                Bubble::Content {
                    "This bubble is aligned to the end. Use this for user messages."
                }
            }
        }
    }
}
