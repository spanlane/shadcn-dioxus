use dioxus::prelude::*;
use shadcn_dioxus::{Bubble, BubbleVariant, Marker, Message, MessageAlign, Spinner};

#[component]
pub fn MessageStreaming() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message::Root { align: MessageAlign::End,
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Check why the nightly integration job failed." }
                    }
                }
            }
            Message::Root { ghost_bubble: true,
                Message::Content {
                    Marker::Root { role: "status",
                        Marker::Icon { Spinner {} }
                        Marker::Content { class: "shimmer", "Checking the build logs..." }
                    }
                    Bubble::Root { variant: BubbleVariant::Ghost,
                        Bubble::Content {
                            "Found a timeout in the database migration step. Inspecting the connection pool configuration next."
                        }
                    }
                }
            }
        }
    }
}
