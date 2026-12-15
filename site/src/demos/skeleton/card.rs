use dioxus::prelude::*;
use shadcn_dioxus::{Card, Skeleton};

#[component]
pub fn SkeletonCard() -> Element {
    rsx! {
        Card::Root {
            class: "w-full max-w-xs",
            Card::Header {
                Skeleton { class: "h-4 w-2/3" }
                Skeleton { class: "h-4 w-1/2" }
            }
            Card::Content {
                Skeleton { class: "aspect-video w-full" }
            }
        }
    }
}
