use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, Bubble, BubbleVariant, Message};

#[component]
pub fn MessageGroupExample() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message::Group {
                Message::Root {
                    Message::Avatar {}
                    Message::Content {
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content { "I checked the registry manifest paths." }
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
                            Bubble::Content {
                                "The component templates and metadata now live under the shared UI registry."
                            }
                        }
                    }
                }
            }
        }
    }
}
