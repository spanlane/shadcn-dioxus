use dioxus::prelude::*;
use shadcn_dioxus::Skeleton;

#[component]
pub fn SkeletonText() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-xs flex-col gap-2",
            Skeleton { class: "h-4 w-full" }
            Skeleton { class: "h-4 w-full" }
            Skeleton { class: "h-4 w-3/4" }
        }
    }
}
