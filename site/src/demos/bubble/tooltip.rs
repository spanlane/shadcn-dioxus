use dioxus::prelude::*;
use shadcn_dioxus::icons::Check;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleReactions, BubbleVariant, Button, ButtonSize,
    ButtonVariant, Tooltip, TooltipContent, TooltipTrigger,
};

#[component]
pub fn BubbleTooltipDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 py-12",
            Bubble { variant: BubbleVariant::Secondary,
                BubbleContent { "Did you remove the stale route?" }
            }
            Bubble { align: BubbleAlign::End,
                BubbleContent { "Yes, removed it from the registry." }
                BubbleReactions { interactive: true,
                    Tooltip {
                        TooltipTrigger {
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
                        TooltipContent { "Read on Jan 5, 2026 at 4:32 PM" }
                    }
                }
            }
        }
    }
}
