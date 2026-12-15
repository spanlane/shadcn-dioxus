use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Tooltip};

#[component]
pub fn TooltipDemo() -> Element {
    rsx! {
        Tooltip::Provider {
            Tooltip::Root {
                Tooltip::Trigger {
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
                Tooltip::Content {
                    p { "Add to library" }
                }
            }
        }
    }
}
