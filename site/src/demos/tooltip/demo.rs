use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger,
};

#[component]
pub fn TooltipDemo() -> Element {
    rsx! {
        TooltipProvider {
            Tooltip {
                TooltipTrigger {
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
                TooltipContent {
                    p { "Add to library" }
                }
            }
        }
    }
}
