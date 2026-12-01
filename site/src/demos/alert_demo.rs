use dioxus::prelude::*;
use shadcn_dioxus::icons::{CircleCheck, TriangleAlert};
use shadcn_dioxus::{
    Alert, AlertAction, AlertDescription, AlertTitle, AlertVariant, Button, ButtonSize,
    ButtonVariant,
};

#[component]
pub fn AlertDemo() -> Element {
    let mut dismissed = use_signal(|| false);

    rsx! {
        div {
            class: "grid w-full max-w-lg gap-4",
            if !dismissed() {
                Alert {
                    has_icon: true,
                    has_action: true,
                    CircleCheck {}
                    AlertTitle { "Deployment complete" }
                    AlertDescription {
                        "Your latest release has been published to production."
                    }
                    AlertAction {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Xs,
                            on_press: move |_| dismissed.set(true),
                            "Dismiss"
                        }
                    }
                }
            } else {
                div {
                    class: "flex items-center justify-between rounded-lg border border-dashed px-4 py-3 text-sm text-muted-foreground",
                    span { "Notice dismissed." }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Xs,
                        on_press: move |_| dismissed.set(false),
                        "Restore"
                    }
                }
            }

            Alert {
                variant: AlertVariant::Destructive,
                has_icon: true,
                TriangleAlert {}
                AlertTitle { "Session expired" }
                AlertDescription {
                    "Please sign in again to continue editing your workspace."
                }
            }
        }
    }
}
