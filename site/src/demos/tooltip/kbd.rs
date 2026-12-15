use dioxus::prelude::*;
use shadcn_dioxus::icons::Save;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Kbd, Tooltip};

#[component]
pub fn TooltipKbd() -> Element {
    rsx! {
        Tooltip::Provider {
            Tooltip::Root {
                Tooltip::Trigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::IconSm,
                                attributes: attrs,
                                "aria-label": "Save changes",
                                Save {}
                            }
                        }
                    }),
                }
                Tooltip::Content {
                    class: "flex items-center gap-1.5",
                    "Save Changes"
                    Kbd::Root { "S" }
                }
            }
        }
    }
}
