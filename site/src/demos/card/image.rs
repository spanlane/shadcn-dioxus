use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, Card, CardAction, CardDescription, CardFooter, CardHeader,
    CardTitle,
};

#[component]
pub fn CardImage() -> Element {
    rsx! {
        Card {
            has_cover: true,
            has_footer: true,
            class: "relative mx-auto w-full max-w-sm pt-0",
            div { class: "absolute inset-0 z-30 aspect-video bg-black/35" }
            img {
                src: "https://avatar.vercel.sh/shadcn1",
                alt: "Event cover",
                class: "relative z-20 aspect-video w-full object-cover brightness-60 grayscale dark:brightness-40",
            }
            CardHeader {
                has_action: true,
                has_description: true,
                CardAction {
                    Badge { variant: BadgeVariant::Secondary, "Featured" }
                }
                CardTitle { "Design systems meetup" }
                CardDescription {
                    "A practical talk on component APIs, accessibility, and shipping faster."
                }
            }
            CardFooter {
                Button { class: "w-full", "View Event" }
            }
        }
    }
}
