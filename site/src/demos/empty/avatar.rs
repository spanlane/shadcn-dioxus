use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, Button, ButtonSize, Empty, EmptyMediaVariant};

#[component]
pub fn EmptyAvatar() -> Element {
    rsx! {
        Empty::Root {
            Empty::Header {
                Empty::Media {
                    variant: EmptyMediaVariant::Default,
                    Avatar::Root {
                        class: "size-12",
                        Avatar::Image {
                            src: "https://github.com/shadcn.png",
                            alt: "@shadcn",
                            class: "grayscale",
                        }
                        Avatar::Fallback { "LR" }
                    }
                }
                Empty::Title { "User Offline" }
                Empty::Description {
                    "This user is currently offline. You can leave a message to notify them or try again later."
                }
            }
            Empty::Content {
                Button { size: ButtonSize::Sm, "Leave Message" }
            }
        }
    }
}
