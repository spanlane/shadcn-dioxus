use dioxus::prelude::*;
use shadcn_dioxus::icons::Check;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleVariant, Button, ButtonSize, ButtonVariant, Tooltip,
};

#[component]
pub fn BubbleTooltipDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 py-12",
            Bubble::Root { variant: BubbleVariant::Secondary,
                Bubble::Content { "Did you remove the stale route?" }
            }
            Bubble::Root { align: BubbleAlign::End,
                Bubble::Content { "Yes, removed it from the registry." }
                Bubble::Reactions { interactive: true,
                    Tooltip::Root {
                        Tooltip::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::IconXs,
                                        "aria-label": "Read receipt",
                                        attributes: attrs,
                                        Check { class: "size-3.5" }
                                    }
                                }
                            }),
                        }
                        Tooltip::Content { "Read on Jan 5, 2026 at 4:32 PM" }
                    }
                }
            }
        }
    }
}
