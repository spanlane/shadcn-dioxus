use dioxus::prelude::*;
use shadcn_dioxus::Skeleton;

use crate::components::language_selector::{Language, use_current_language};

#[component]
pub fn SkeletonRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let dir_str = lang.dir_str();

    rsx! {
        div {
            class: "flex items-center gap-4",
            dir: "{dir_str}",
            Skeleton { class: "size-12 rounded-full" }
            div {
                class: "space-y-2",
                Skeleton { class: "h-4 w-[250px]" }
                Skeleton { class: "h-4 w-[200px]" }
            }
        }
    }
}
