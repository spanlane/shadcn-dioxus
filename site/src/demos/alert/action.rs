use dioxus::prelude::*;
use shadcn_dioxus::{Alert, Button, ButtonSize, ButtonVariant};

#[component]
pub fn AlertActionExample() -> Element {
    rsx! {
        Alert::Root { has_action: true, class: "max-w-md",
            Alert::Title { "Dark mode is now available" }
            Alert::Description { "Enable it under your profile settings to get started." }
            Alert::Action {
                Button { size: ButtonSize::Xs, variant: ButtonVariant::Default, "Enable" }
            }
        }
    }
}
