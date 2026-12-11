use dioxus::prelude::*;
use shadcn_dioxus::icons::ChevronDown;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleVariant, Button, ButtonVariant, Collapsible,
    CollapsibleTrigger,
};

const FULL_TEXT: &str = "The accessibility review found two focus states that were visually too subtle in dark mode.\n\nI checked the dialog, menu, and drawer paths because each one renders focusable controls inside a layered surface.\n\nThe dialog and drawer are fine. The menu needs the hover and focus tokens split so keyboard focus stays visible when the pointer is not involved.\n\nI also recommend keeping the change in the style file instead of the primitive so the other themes can choose their own focus treatment later.";
const PREVIEW_LEN: usize = 180;

#[component]
pub fn BubbleCollapsible() -> Element {
    let mut open = use_signal(|| false);
    let is_open = open();
    let preview = format!("{}...", &FULL_TEXT[..PREVIEW_LEN]);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Bubble { variant: BubbleVariant::Muted,
                BubbleContent { "How can I help you today?" }
            }
            Bubble { variant: BubbleVariant::Muted, align: BubbleAlign::End,
                BubbleContent { class: "whitespace-pre-line",
                    Collapsible {
                        open: Some(is_open),
                        on_open_change: move |next| open.set(next),
                        div {
                            {if is_open { FULL_TEXT } else { preview.as_str() }}
                        }
                        CollapsibleTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Link,
                                        class: "gap-1 p-0 text-muted-foreground",
                                        attributes: attrs,
                                        {if is_open { "Show less" } else { "Show more" }}
                                        ChevronDown {
                                            class: if is_open { "size-4 rotate-180" } else { "size-4" },
                                            "data-icon": "inline-end",
                                        }
                                    }
                                }
                            }),
                        }
                    }
                }
            }
        }
    }
}
