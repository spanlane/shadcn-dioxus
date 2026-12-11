use dioxus::prelude::*;
use shadcn_dioxus::{Card, CardContent, CardHeader, Skeleton};

#[component]
pub fn SkeletonCard() -> Element {
    rsx! {
        Card {
            class: "w-full max-w-xs",
            CardHeader {
                Skeleton { class: "h-4 w-2/3" }
                Skeleton { class: "h-4 w-1/2" }
            }
            CardContent {
                Skeleton { class: "aspect-video w-full" }
            }
        }
    }
}
