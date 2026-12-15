use dioxus::prelude::*;
use shadcn_dioxus::Avatar;

#[component]
pub fn AvatarWithBadge() -> Element {
    rsx! {
        Avatar::Root {
            Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
            Avatar::Fallback { "CN" }
            Avatar::Badge { class: "bg-green-600 dark:bg-green-800" }
        }
    }
}
