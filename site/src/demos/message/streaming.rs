use dioxus::prelude::*;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Marker, MarkerContent, MarkerIcon, Message, MessageAlign,
    MessageContent, Spinner,
};

#[component]
pub fn MessageStreaming() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-6 py-12",
            Message { align: MessageAlign::End,
                MessageContent {
                    Bubble {
                        BubbleContent { "Check why the nightly integration job failed." }
                    }
                }
            }
            Message { ghost_bubble: true,
                MessageContent {
                    Marker { role: "status",
                        MarkerIcon { Spinner {} }
                        MarkerContent { class: "shimmer", "Checking the build logs..." }
                    }
                    Bubble { variant: BubbleVariant::Ghost,
                        BubbleContent {
                            "Found a timeout in the database migration step. Inspecting the connection pool configuration next."
                        }
                    }
                }
            }
        }
    }
}
