use dioxus::prelude::*;
use shadcn_dioxus::Alert;
use shadcn_dioxus::icons::{CircleCheck, Info};

#[component]
pub fn AlertDemo() -> Element {
    rsx! {
        div { class: "grid w-full max-w-md items-start gap-4",
            Alert::Root { has_icon: true,
                CircleCheck {}
                Alert::Title { "Payment successful" }
                Alert::Description {
                    "Your payment of $29.99 has been processed. A receipt has been sent to your email address."
                }
            }
            Alert::Root { has_icon: true,
                Info {}
                Alert::Title { "New feature available" }
                Alert::Description {
                    "We've added dark mode support. You can enable it in your account settings."
                }
            }
        }
    }
}
