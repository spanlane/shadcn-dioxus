use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonVariant, Kbd, KbdGroup, Tooltip, TooltipContent, TooltipProvider,
    TooltipTrigger,
};

#[component]
pub fn KbdTooltip() -> Element {
    rsx! {
        TooltipProvider {
            div {
                class: "flex flex-wrap gap-4",
                ButtonGroup {
                    Tooltip {
                        TooltipTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        "Save"
                                    }
                                }
                            }),
                        }
                        TooltipContent {
                            "Save Changes "
                            Kbd { "S" }
                        }
                    }
                    Tooltip {
                        TooltipTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        "Print"
                                    }
                                }
                            }),
                        }
                        TooltipContent {
                            "Print Document "
                            KbdGroup {
                                Kbd { "Ctrl" }
                                Kbd { "P" }
                            }
                        }
                    }
                }
            }
        }
    }
}
