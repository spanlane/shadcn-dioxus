use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant, Button, Card};

#[component]
pub fn CardImage() -> Element {
    rsx! {
        Card::Root {
            has_cover: true,
            has_footer: true,
            class: "relative mx-auto w-full max-w-sm pt-0",
            div { class: "absolute inset-0 z-30 aspect-video bg-black/35" }
            img {
                src: "https://avatar.vercel.sh/shadcn1",
                alt: "Event cover",
                class: "relative z-20 aspect-video w-full object-cover brightness-60 grayscale dark:brightness-40",
            }
            Card::Header {
                has_action: true,
                has_description: true,
                Card::Action {
                    Badge { variant: BadgeVariant::Secondary, "Featured" }
                }
                Card::Title { "Design systems meetup" }
                Card::Description {
                    "A practical talk on component APIs, accessibility, and shipping faster."
                }
            }
            Card::Footer {
                Button { class: "w-full", "View Event" }
            }
        }
    }
}
