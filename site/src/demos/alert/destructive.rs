use dioxus::prelude::*;
use dioxus_icons::lucide::CircleAlert;
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle, AlertVariant};

#[component]
pub fn AlertDestructive() -> Element {
    rsx! {
        Alert {
            variant: AlertVariant::Destructive,
            has_icon: true,
            class: "max-w-md",
            CircleAlert { class: "size-4", "aria-hidden": "true" }
            AlertTitle { "Payment failed" }
            AlertDescription {
                "Your payment could not be processed. Please check your payment method and try again."
            }
        }
    }
}
