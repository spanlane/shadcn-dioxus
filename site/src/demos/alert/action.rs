use dioxus::prelude::*;
use shadcn_dioxus::{Alert, AlertAction, AlertDescription, AlertTitle, Button, ButtonSize, ButtonVariant};

#[component]
pub fn AlertActionExample() -> Element {
    rsx! {
        Alert { has_action: true, class: "max-w-md",
            AlertTitle { "Dark mode is now available" }
            AlertDescription { "Enable it under your profile settings to get started." }
            AlertAction {
                Button { size: ButtonSize::Xs, variant: ButtonVariant::Default, "Enable" }
            }
        }
    }
}
