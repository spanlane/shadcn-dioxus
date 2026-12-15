use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, Bubble, BubbleVariant, Message, MessageAlign};

#[component]
pub fn MessageAvatarDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message::Root {
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/maxleiter.png", alt: "@max" }
                        Avatar::Fallback { "ML" }
                    }
                }
                Message::Content {
                    Bubble::Root { variant: BubbleVariant::Muted,
                        Bubble::Content { "The build failed during dependency installation." }
                    }
                }
            }
            Message::Root { align: MessageAlign::End,
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/shadcn.png", alt: "@me" }
                        Avatar::Fallback { "ME" }
                    }
                }
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Can you share the exact error?" }
                    }
                }
            }
            Message::Root {
                Message::Avatar {
                    Avatar::Root {
                        Avatar::Image { src: "https://github.com/maxleiter.png", alt: "@max" }
                        Avatar::Fallback { "ML" }
                    }
                }
                Message::Content {
                    Bubble::Group {
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content { "Here's the error from the logs" }
                        }
                        Bubble::Root { variant: BubbleVariant::Muted,
                            Bubble::Content {
                                "Something went wrong with the build. The packages are not installed correctly. Try running the build again."
                            }
                        }
                    }
                }
            }
        }
    }
}
