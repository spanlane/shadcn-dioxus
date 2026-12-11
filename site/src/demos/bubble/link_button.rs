use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleVariant};

#[component]
pub fn BubbleLinkButtonDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent { "How can I help you today?" }
            }
            BubbleGroup {
                Bubble { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                    BubbleContent {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                button {
                                    r#type: "button",
                                    onclick: move |_| {
                                        let _ = toast::message("You clicked forgot password", None);
                                    },
                                    ..attrs,
                                    "I forgot my password"
                                }
                            }
                        }),
                    }
                }
                Bubble { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                    BubbleContent {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                button {
                                    r#type: "button",
                                    onclick: move |_| {
                                        let _ = toast::message(
                                            "You clicked help with subscription",
                                            None,
                                        );
                                    },
                                    ..attrs,
                                    "I need help with my subscription"
                                }
                            }
                        }),
                    }
                }
                Bubble { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                    BubbleContent {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                button {
                                    r#type: "button",
                                    onclick: move |_| {
                                        let _ = toast::message(
                                            "You clicked something else. Talk to a human.",
                                            None,
                                        );
                                    },
                                    ..attrs,
                                    "Something else. Talk to a human."
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
