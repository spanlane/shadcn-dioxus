use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, Bubble, BubbleVariant, Marker, MarkerVariant, Message, MessageAlign};

#[component]
pub fn MessageThread() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "Today" }
            }
            Message::Group {
                Message::Root {
                    Message::Avatar {}
                    Message::Content {
                        Message::Header { "Alex" }
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content { "I pushed the updated token presets to staging." }
                        }
                    }
                }
                Message::Root {
                    Message::Avatar {
                        Avatar::Root {
                            Avatar::Image { src: "https://github.com/maxleiter.png", alt: "@alex" }
                            Avatar::Fallback { "AL" }
                        }
                    }
                    Message::Content {
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content { "Can you verify the contrast ratios in dark mode?" }
                        }
                    }
                }
            }
            Message::Root { align: MessageAlign::End, has_footer: true,
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/shadcn.png", alt: "@me" }
                        Avatar::Fallback { "ME" }
                    }
                }
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Checked both themes — contrast looks solid across cards and popovers." }
                        Bubble::Reactions { role: "img", "aria-label": "Reaction: party popper",
                            span { "🎉" }
                        }
                    }
                    Message::Footer { "Read 2m ago" }
                }
            }
            Marker::Root { role: "status",
                Marker::Content { class: "shimmer", "Alex is typing..." }
            }
        }
    }
}
