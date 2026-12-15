use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{Bubble, BubbleAlign, BubbleVariant};

#[component]
pub fn BubbleLinkButtonDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble::Root { variant: BubbleVariant::Muted,
                Bubble::Content { "How can I help you today?" }
            }
            Bubble::Group {
                Bubble::Root { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                    Bubble::Content {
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
                Bubble::Root { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                    Bubble::Content {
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
                Bubble::Root { variant: BubbleVariant::Tinted, align: BubbleAlign::End,
                    Bubble::Content {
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
