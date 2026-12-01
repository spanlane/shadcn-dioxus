use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Tooltip, TooltipContent, TooltipProvider, TooltipSide, TooltipTrigger,
};

#[component]
pub fn TooltipDemo() -> Element {
    rsx! {
        TooltipProvider {
            div {
                class: "flex flex-wrap items-center justify-center gap-3",
                Tooltip {
                    TooltipTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "Hover"
                                }
                            }
                        }),
                    }
                    TooltipContent {
                        p { "Add to library" }
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "Bottom"
                                }
                            }
                        }),
                    }
                    TooltipContent {
                        side: TooltipSide::Bottom,
                        side_offset: 6.0,
                        p { "Opens below the trigger" }
                    }
                }
            }
        }
    }
}
