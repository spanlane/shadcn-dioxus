use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger,
};

#[component]
pub fn TooltipDisabled() -> Element {
    rsx! {
        TooltipProvider {
            Tooltip {
                TooltipTrigger {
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
                TooltipContent {
                    p { "This feature is currently unavailable" }
                }
            }
        }
    }
}
