use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardFooter, CardHeader,
    CardSize, CardTitle,
};

#[component]
pub fn CardSmall() -> Element {
    rsx! {
        Card {
            size: CardSize::Sm,
            has_footer: true,
            class: "mx-auto w-full max-w-sm",
            CardHeader {
                has_description: true,
                CardTitle { "Small Card" }
                CardDescription {
                    "This card uses the small size variant."
                }
            }
            CardContent {
                p {
                    "The card component supports a size prop that can be set to CardSize::Sm for a more compact appearance."
                }
            }
            CardFooter {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "w-full",
                    "Action"
                }
            }
        }
    }
}
