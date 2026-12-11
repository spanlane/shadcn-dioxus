use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Bubble, BubbleContent, BubbleGroup, BubbleReactions,
    BubbleVariant, Marker, MarkerContent, Message, MessageAlign, MessageAvatar, MessageContent,
    MessageFooter,
};

#[component]
pub fn MessageDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message { align: MessageAlign::End,
                MessageAvatar {
                    Avatar {
                        AvatarImage { src: "https://github.com/shadcn.png", alt: "@me" }
                        AvatarFallback { "ME" }
                    }
                }
                MessageContent {
                    Bubble {
                        BubbleContent { "Deploying to prod real quick." }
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
                        BubbleContent { "It's 4:55 PM. On a Friday." }
                    }
                }
            }
            Message { align: MessageAlign::End, has_footer: true,
                MessageAvatar {
                    Avatar {
                        AvatarImage { src: "https://github.com/shadcn.png", alt: "@me" }
                        AvatarFallback { "ME" }
                    }
                }
                MessageContent {
                    Bubble {
                        BubbleContent { "It's a one-line change." }
                    }
                    MessageFooter { "Delivered" }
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
                    BubbleGroup {
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent { "It's always a one-line change." }
                        }
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent { "Alright, let me take a look." }
                            BubbleReactions { role: "img", "aria-label": "Reaction: thumbs up",
                                span { "👍" }
                            }
                        }
                    }
                }
            }
            Marker { role: "status",
                MarkerContent { class: "shimmer",
                    span { class: "font-medium", "Oliver" }
                    " is typing..."
                }
            }
        }
    }
}
