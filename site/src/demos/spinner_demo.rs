use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant, Button, ButtonVariant, Spinner};

#[component]
pub fn SpinnerDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-4",
            Spinner {}
            Spinner { class: "size-6 text-primary" }
            Button {
                variant: ButtonVariant::Outline,
                disabled: true,
                class: "gap-2",
                Spinner {}
                "Loading..."
            }
            Badge {
                variant: BadgeVariant::Secondary,
                class: "gap-1.5",
                Spinner { class: "size-3" }
                "Syncing"
            }
        }
    }
}
