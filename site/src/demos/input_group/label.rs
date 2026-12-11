use dioxus::prelude::*;
use dioxus_icons::lucide::Info;
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupInput, Label, Tooltip, TooltipContent, TooltipProvider,
    TooltipTrigger,
};

#[component]
pub fn InputGroupLabel() -> Element {
    rsx! {
        TooltipProvider {
            div {
                class: "grid w-full max-w-sm gap-4",
                InputGroup {
                    InputGroupInput { id: "input-group-handle", placeholder: "dioxus" }
                    InputGroupAddon {
                        Label { r#for: "input-group-handle", "@" }
                    }
                }
                InputGroup {
                    has_block_addon: true,
                    InputGroupInput {
                        id: "input-group-email",
                        placeholder: "hello@example.com",
                    }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::BlockStart,
                        Label {
                            r#for: "input-group-email",
                            class: "text-foreground",
                            "Email"
                        }
                        Tooltip {
                            TooltipTrigger {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        InputGroupButton {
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
                            TooltipContent {
                                p { "We'll use this to send you notifications" }
                            }
                        }
                    }
                }
            }
        }
    }
}
