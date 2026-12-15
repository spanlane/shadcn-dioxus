use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, RefreshCcw, ThumbsDown, ThumbsUp};
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Bubble, BubbleVariant, Button, ButtonSize, ButtonVariant, Message, MessageAlign,
};

#[component]
pub fn MessageActions() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Message::Root { has_footer: true,
                Message::Content {
                    Bubble::Root { variant: BubbleVariant::Muted,
                        Bubble::Content { "The install failure is coming from the workspace package." }
                    }
                    Message::Footer {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            "aria-label": "Copy",
                            title: "Copy",
                            on_click: move |_| {
                                let _ = toast::message("Message copied to clipboard", None);
                            },
                            Copy { class: "size-4", "aria-hidden": "true" }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            "aria-label": "Like",
                            title: "Like",
                            on_click: move |_| {
                                let _ = toast::message("Marked helpful", None);
                            },
                            ThumbsUp { class: "size-4", "aria-hidden": "true" }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            "aria-label": "Dislike",
                            title: "Dislike",
                            on_click: move |_| {
                                let _ = toast::message("Feedback recorded", None);
                            },
                            ThumbsDown { class: "size-4", "aria-hidden": "true" }
                        }
                    }
                }
            }
            Message::Root { align: MessageAlign::End, has_footer: true,
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Okay drop me a link. Taking a look..." }
                    }
                    Message::Footer { class: "gap-2",
                        span { class: "font-normal text-destructive", "Failed to send" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconXs,
                            title: "Retry",
                            "aria-label": "Retry",
                            on_click: move |_| {
                                let _ = toast::message("Retrying delivery...", None);
                            },
                            RefreshCcw { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
            }
        }
    }
}
