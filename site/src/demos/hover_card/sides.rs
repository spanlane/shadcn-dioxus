use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, HoverCard, HoverCardContent, HoverCardSide, HoverCardTrigger,
};

const HOVER_CARD_SIDES: [(HoverCardSide, &str); 4] = [
    (HoverCardSide::Left, "left"),
    (HoverCardSide::Top, "top"),
    (HoverCardSide::Bottom, "bottom"),
    (HoverCardSide::Right, "right"),
];

#[component]
pub fn HoverCardSides() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap justify-center gap-2",
            for (side, label) in HOVER_CARD_SIDES {
                HoverCard {
                    key: "{label}",
                    open_delay: 100,
                    close_delay: 100,
                    HoverCardTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    class: "capitalize",
                                    attributes: attrs,
                                    "{label}"
                                }
                            }
                        }),
                    }
                    HoverCardContent {
                        side: side,
                        div {
                            class: "flex flex-col gap-1",
                            h4 { class: "font-medium", "Hover Card" }
                            p { "This hover card appears on the {label} side of the trigger." }
                        }
                    }
                }
            }
        }
    }
}
