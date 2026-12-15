use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{Avatar, Button, ButtonSize, Empty};

#[component]
pub fn EmptyAvatarGroup() -> Element {
    rsx! {
        Empty::Root {
            Empty::Header {
                Empty::Media {
                    div {
                        class: "flex -space-x-2 *:data-[slot=avatar]:size-12 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background *:data-[slot=avatar]:grayscale",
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
                Empty::Title { "No Team Members" }
                Empty::Description {
                    "Invite your team to collaborate on this project."
                }
            }
            Empty::Content {
                Button {
                    size: ButtonSize::Sm,
                    Plus { class: "size-4", "aria-hidden": "true" }
                    "Invite Members"
                }
            }
        }
    }
}
