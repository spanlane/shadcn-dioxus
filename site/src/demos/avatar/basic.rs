use dioxus::prelude::*;
use shadcn_dioxus::Avatar;

#[component]
pub fn AvatarBasic() -> Element {
    rsx! {
        Avatar::Root {
            Avatar::Image {
                src: "https://github.com/shadcn.png",
                alt: "@shadcn",
                class: "grayscale",
            }
            Avatar::Fallback { "CN" }
        }
    }
}
