use dioxus::prelude::*;
use dioxus_icons::lucide::Info;
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, Label, Tooltip,
};

#[component]
pub fn InputGroupLabel() -> Element {
    rsx! {
        Tooltip::Provider {
            div {
                class: "grid w-full max-w-sm gap-4",
                InputGroup::Root {
                    InputGroup::Input { id: "input-group-handle", placeholder: "dioxus" }
                    InputGroup::Addon {
                        Label { r#for: "input-group-handle", "@" }
                    }
                }
                InputGroup::Root {
                    has_block_addon: true,
                    InputGroup::Input {
                        id: "input-group-email",
                        placeholder: "hello@example.com",
                    }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::BlockStart,
                        Label {
                            r#for: "input-group-email",
                            class: "text-foreground",
                            "Email"
                        }
                        Tooltip::Root {
                            Tooltip::Trigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroup::Button {
                                            variant: ButtonVariant::Ghost,
                                            size: InputGroupButtonSize::IconXs,
                                            class: "ms-auto rounded-full",
                                            "aria-label": "Help",
                                            attributes: attrs,
                                            Info { class: "size-4", "aria-hidden": "true" }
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
            }
        }
    }
}
