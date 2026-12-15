use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant, Field, Input};

#[component]
pub fn InputBadge() -> Element {
    rsx! {
        Field::Root {
            Field::Label {
                r#for: "input-badge",
                class: "w-full",
                "Webhook URL"
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "ms-auto",
                    "Beta"
                }
            }
            Input {
                id: "input-badge",
                r#type: "url",
                placeholder: "https://api.example.com/webhook",
            }
        }
    }
}
