use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleQuestionMark, Info};
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupInput, Tooltip, TooltipContent, TooltipProvider, TooltipSide,
    TooltipTrigger,
};

#[component]
pub fn InputGroupTooltip() -> Element {
    rsx! {
        TooltipProvider {
            div {
                class: "grid w-full max-w-sm gap-4",
                InputGroup {
                    InputGroupInput {
                        placeholder: "Enter password",
                        r#type: "password",
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::InlineEnd,
                        has_button: true,
                        Tooltip {
                            TooltipTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroupButton {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            "aria-label": "Info",
                                            attributes: attrs,
                                            Info { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            TooltipContent {
                                p { "Password must be at least 8 characters" }
                            }
                        }
                    }
                }
                InputGroup {
                    InputGroupInput { placeholder: "Your email address" }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::InlineEnd,
                        has_button: true,
                        Tooltip {
                            TooltipTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroupButton {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            "aria-label": "Help",
                                            attributes: attrs,
                                            CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            TooltipContent {
                                p { "We'll use this to send you notifications" }
                            }
                        }
                    }
                }
                InputGroup {
                    InputGroupInput { placeholder: "Enter API key" }
                    InputGroupAddon {
                        has_button: true,
                        Tooltip {
                            TooltipTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroupButton {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            "aria-label": "Help",
                                            attributes: attrs,
                                            CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            TooltipContent {
                                side: TooltipSide::Left,
                                p { "Click for help with API keys" }
                            }
                        }
                    }
                }
            }
        }
    }
}
