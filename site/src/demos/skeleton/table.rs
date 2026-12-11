use dioxus::prelude::*;
use shadcn_dioxus::Skeleton;

#[component]
pub fn SkeletonTable() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-2",
            for index in 0..5 {
                div {
                    key: "{index}",
                    class: "flex gap-4",
                    Skeleton { class: "h-4 flex-1" }
                    Skeleton { class: "h-4 w-24" }
                    Skeleton { class: "h-4 w-20" }
                }
            }
        }
    }
}
