use dioxus::prelude::*;
use shadcn_dioxus::icons::Save;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Kbd, Tooltip, TooltipContent, TooltipProvider,
    TooltipTrigger,
};

#[component]
pub fn TooltipKbd() -> Element {
    rsx! {
        TooltipProvider {
            Tooltip {
                TooltipTrigger {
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
                TooltipContent {
                    class: "flex items-center gap-1.5",
                    "Save Changes"
                    Kbd { "S" }
                }
            }
        }
    }
}
