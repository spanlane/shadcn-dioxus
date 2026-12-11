use dioxus::prelude::*;
use shadcn_dioxus::icons::TriangleAlert;
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle};

#[component]
pub fn AlertColors() -> Element {
    rsx! {
        Alert {
            has_icon: true,
            class: "max-w-md border-amber-200 bg-amber-50 text-amber-900 dark:border-amber-900 dark:bg-amber-950 dark:text-amber-50",
            TriangleAlert {}
            AlertTitle { "Your subscription will expire in 3 days." }
            AlertDescription {
                "Renew now to avoid service interruption or upgrade to a paid plan to continue using the service."
            }
        }
    }
}
