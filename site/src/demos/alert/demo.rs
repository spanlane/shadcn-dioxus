use dioxus::prelude::*;
use shadcn_dioxus::icons::{CircleCheck, Info};
use shadcn_dioxus::{Alert, AlertDescription, AlertTitle};

#[component]
pub fn AlertDemo() -> Element {
    rsx! {
        div { class: "grid w-full max-w-md items-start gap-4",
            Alert { has_icon: true,
                CircleCheck {}
                AlertTitle { "Payment successful" }
                AlertDescription {
                    "Your payment of $29.99 has been processed. A receipt has been sent to your email address."
                }
            }
            Alert { has_icon: true,
                Info {}
                AlertTitle { "New feature available" }
                AlertDescription {
                    "We've added dark mode support. You can enable it in your account settings."
                }
            }
        }
    }
}
