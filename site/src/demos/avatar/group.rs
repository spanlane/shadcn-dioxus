use dioxus::prelude::*;
use shadcn_dioxus::Avatar;

#[component]
pub fn AvatarGroupExample() -> Element {
    rsx! {
        Avatar::Group { class: "grayscale",
            Avatar::Root {
                Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                Avatar::Fallback { "CN" }
            }
            Avatar::Root {
                Avatar::Image { src: "https://github.com/maxleiter.png", alt: "@maxleiter" }
                Avatar::Fallback { "LR" }
            }
            Avatar::Root {
                Avatar::Image { src: "https://github.com/evilrabbit.png", alt: "@evilrabbit" }
                Avatar::Fallback { "ER" }
            }
        }
    }
}
