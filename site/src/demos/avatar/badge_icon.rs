use dioxus::prelude::*;
use shadcn_dioxus::Avatar;
use shadcn_dioxus::icons::Plus;

#[component]
pub fn AvatarBadgeIconExample() -> Element {
    rsx! {
        Avatar::Root { class: "grayscale",
            Avatar::Image { src: "https://github.com/pranathip.png", alt: "@pranathip" }
            Avatar::Fallback { "PP" }
            Avatar::Badge {
                Plus {}
            }
        }
    }
}
