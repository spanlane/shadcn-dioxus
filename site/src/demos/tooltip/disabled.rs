use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Tooltip};

#[component]
pub fn TooltipDisabled() -> Element {
    rsx! {
        Tooltip::Provider {
            Tooltip::Root {
                Tooltip::Trigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            span {
                                class: "inline-block w-fit",
                                tabindex: "0",
                                ..attrs,
                                Button {
                                    variant: ButtonVariant::Outline,
                                    disabled: true,
                                    "Disabled"
                                }
                            }
                        }
                    }),
                }
                Tooltip::Content {
                    p { "This feature is currently unavailable" }
                }
            }
        }
    }
}
