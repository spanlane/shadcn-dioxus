use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonGroup, ButtonVariant, Kbd, Tooltip};

#[component]
pub fn KbdTooltip() -> Element {
    rsx! {
        Tooltip::Provider {
            div {
                class: "flex flex-wrap gap-4",
                ButtonGroup::Root {
                    Tooltip::Root {
                        Tooltip::Trigger {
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
                        Tooltip::Content {
                            "Save Changes "
                            Kbd::Root { "S" }
                        }
                    }
                    Tooltip::Root {
                        Tooltip::Trigger {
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
                        Tooltip::Content {
                            "Print Document "
                            Kbd::Group {
                                Kbd::Root { "Ctrl" }
                                Kbd::Root { "P" }
                            }
                        }
                    }
                }
            }
        }
    }
}
