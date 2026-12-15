use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Tooltip, TooltipSide};

const SIDES: &[(TooltipSide, &str)] = &[
    (TooltipSide::Left, "Left"),
    (TooltipSide::Top, "Top"),
    (TooltipSide::Bottom, "Bottom"),
    (TooltipSide::Right, "Right"),
];

#[component]
pub fn TooltipSides() -> Element {
    rsx! {
        Tooltip::Provider {
            div {
                class: "flex flex-wrap gap-2",
                for &(side, label) in SIDES {
                    Tooltip::Root {
                        key: "{label}",
                        Tooltip::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        class: "w-fit capitalize",
                                        attributes: attrs,
                                        "{label}"
                                    }
                                }
                            }),
                        }
                        Tooltip::Content {
                            side: side,
                            p { "Add to library" }
                        }
                    }
                }
            }
        }
    }
}
