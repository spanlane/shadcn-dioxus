use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Bubble, BubbleContent, BubbleGroup, BubbleVariant,
    Message, MessageAlign, MessageAvatar, MessageContent,
};

#[component]
pub fn MessageAvatarDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message {
                MessageAvatar {
                    Avatar {
                        AvatarImage { src: "https://github.com/maxleiter.png", alt: "@max" }
                        AvatarFallback { "ML" }
                    }
                }
                MessageContent {
                    Bubble { variant: BubbleVariant::Muted,
                        BubbleContent { "The build failed during dependency installation." }
                    }
                }
            }
            Message { align: MessageAlign::End,
                MessageAvatar {
                    Avatar {
                        AvatarImage { src: "https://github.com/shadcn.png", alt: "@me" }
                        AvatarFallback { "ME" }
                    }
                }
                MessageContent {
                    Bubble {
                        BubbleContent { "Can you share the exact error?" }
                    }
                }
            }
            Message {
                MessageAvatar {
                    Avatar {
                        AvatarImage { src: "https://github.com/maxleiter.png", alt: "@max" }
                        AvatarFallback { "ML" }
                    }
                }
                MessageContent {
                    BubbleGroup {
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent { "Here's the error from the logs" }
                        }
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent {
                                "Something went wrong with the build. The packages are not installed correctly. Try running the build again."
                            }
                        }
                    }
                }
            }
        }
    }
}
