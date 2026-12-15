use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleQuestionMark, Info};
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, Tooltip, TooltipSide,
};

#[component]
pub fn InputGroupTooltip() -> Element {
    rsx! {
        Tooltip::Provider {
            div {
                class: "grid w-full max-w-sm gap-4",
                InputGroup::Root {
                    InputGroup::Input {
                        placeholder: "Enter password",
                        r#type: "password",
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::InlineEnd,
                        has_button: true,
                        Tooltip::Root {
                            Tooltip::Trigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroup::Button {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            "aria-label": "Info",
                                            attributes: attrs,
                                            Info { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            Tooltip::Content {
                                p { "Password must be at least 8 characters" }
                            }
                        }
                    }
                }
                InputGroup::Root {
                    InputGroup::Input { placeholder: "Your email address" }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::InlineEnd,
                        has_button: true,
                        Tooltip::Root {
                            Tooltip::Trigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroup::Button {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            "aria-label": "Help",
                                            attributes: attrs,
                                            CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            Tooltip::Content {
                                p { "We'll use this to send you notifications" }
                            }
                        }
                    }
                }
                InputGroup::Root {
                    InputGroup::Input { placeholder: "Enter API key" }
                    InputGroup::Addon {
                        has_button: true,
                        Tooltip::Root {
                            Tooltip::Trigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroup::Button {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            "aria-label": "Help",
                                            attributes: attrs,
                                            CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                                        }
                                    }
                                }),
                            }
                            Tooltip::Content {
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
