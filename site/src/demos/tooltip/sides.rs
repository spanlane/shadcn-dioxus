use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Tooltip, TooltipContent, TooltipProvider, TooltipSide, TooltipTrigger,
};

const SIDES: &[(TooltipSide, &str)] = &[
    (TooltipSide::Left, "Left"),
    (TooltipSide::Top, "Top"),
    (TooltipSide::Bottom, "Bottom"),
    (TooltipSide::Right, "Right"),
];

#[component]
pub fn TooltipSides() -> Element {
    rsx! {
        TooltipProvider {
            div {
                class: "flex flex-wrap gap-2",
                for &(side, label) in SIDES {
                    Tooltip {
                        key: "{label}",
                        TooltipTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        class: "w-fit",
                                        attributes: attrs,
                                        "{label}"
                                    }
                                }
                            }),
                        }
                        TooltipContent {
                            side: side,
                            p { "Add to library" }
                        }
                    }
                }
            }
        }
    }
}
