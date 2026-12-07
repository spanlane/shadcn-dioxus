use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, Button, ButtonSize, ButtonVariant, Card, CardAction, CardDescription, CardHeader,
    CardSize, CardTitle,
};

const AREA_PATH: &str = "M0 52L18 40L36 46L54 70L72 50L100 49V86H0Z";
const STROKE_PATH: &str = "M0 52L18 40L36 46L54 70L72 50L100 49";

#[component]
pub fn AnalyticsCard() -> Element {
    rsx! {
        Card {
            size: CardSize::Sm,
            class: "mx-auto w-full max-w-sm data-[size=sm]:pb-0",
            CardHeader { has_action: true, has_description: true,
                CardTitle { "Analytics" }
                CardDescription {
                    "418.2K Visitors "
                    Badge { "+10%" }
                }
                CardAction {
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        "View Analytics"
                    }
                }
            }
            svg {
                view_box: "0 0 100 86",
                preserve_aspect_ratio: "none",
                class: "aspect-[1/0.35] w-full text-chart-1",
                role: "img",
                "aria-label": "Visitor trend",
                path { d: AREA_PATH, fill: "currentColor", opacity: "0.28" }
                path {
                    d: STROKE_PATH,
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "1.5",
                    vector_effect: "non-scaling-stroke",
                }
            }
        }
    }
}
