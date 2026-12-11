use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Bubble, BubbleContent, BubbleVariant, Message,
    MessageAvatar, MessageContent, MessageGroup,
};

#[component]
pub fn MessageGroupExample() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            MessageGroup {
                Message {
                    MessageAvatar {}
                    MessageContent {
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent { "I checked the registry manifest paths." }
                        }
                    }
                }
                Message {
                    MessageAvatar {
                        Avatar {
                            AvatarImage { src: "https://github.com/evilrabbit.png", alt: "@rabbit" }
                            AvatarFallback { "ER" }
                        }
                    }
                    MessageContent {
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent {
                                "The component templates and metadata now live under the shared UI registry."
                            }
                        }
                    }
                }
            }
        }
    }
}
