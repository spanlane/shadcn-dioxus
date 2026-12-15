use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, Bubble, BubbleVariant, Marker, Message, MessageAlign};

#[component]
pub fn MessageDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message::Root { align: MessageAlign::End,
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/shadcn.png", alt: "@me" }
                        Avatar::Fallback { "ME" }
                    }
                }
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Deploying to prod real quick." }
                    }
                }
            }
            Message::Root {
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/evilrabbit.png", alt: "@rabbit" }
                        Avatar::Fallback { "ER" }
                    }
                }
                Message::Content {
                    Bubble::Root { variant: BubbleVariant::Muted,
                        Bubble::Content { "It's 4:55 PM. On a Friday." }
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
                        Bubble::Content { "It's a one-line change." }
                    }
                    Message::Footer { "Delivered" }
                }
            }
            Message::Root {
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/evilrabbit.png", alt: "@rabbit" }
                        Avatar::Fallback { "ER" }
                    }
                }
                Message::Content {
                    Bubble::Group {
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content { "It's always a one-line change." }
                        }
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content { "Alright, let me take a look." }
                            Bubble::Reactions { role: "img", "aria-label": "Reaction: thumbs up",
                                span { "👍" }
                            }
                        }
                    }
                }
            }
            Marker::Root { role: "status",
                Marker::Content { class: "shimmer",
                    span { class: "font-medium", "Oliver" }
                    " is typing..."
                }
            }
        }
    }
}
