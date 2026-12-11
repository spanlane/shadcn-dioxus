use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Bubble, BubbleContent, BubbleReactions, BubbleVariant,
    Marker, MarkerContent, MarkerVariant, Message, MessageAlign, MessageAvatar, MessageContent,
    MessageFooter, MessageGroup, MessageHeader,
};

#[component]
pub fn MessageThread() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "Today" }
            }
            MessageGroup {
                Message {
                    MessageAvatar {}
                    MessageContent {
                        MessageHeader { "Alex" }
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent { "I pushed the updated token presets to staging." }
                        }
                    }
                }
                Message {
                    MessageAvatar {
                        Avatar {
                            AvatarImage { src: "https://github.com/maxleiter.png", alt: "@alex" }
                            AvatarFallback { "AL" }
                        }
                    }
                    MessageContent {
                        Bubble { variant: BubbleVariant::Muted,
                            BubbleContent { "Can you verify the contrast ratios in dark mode?" }
                        }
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
                        BubbleContent { "Checked both themes — contrast looks solid across cards and popovers." }
                        BubbleReactions { role: "img", "aria-label": "Reaction: party popper",
                            span { "🎉" }
                        }
                    }
                    MessageFooter { "Read 2m ago" }
                }
            }
            Marker { role: "status",
                MarkerContent { class: "shimmer", "Alex is typing..." }
            }
        }
    }
}
