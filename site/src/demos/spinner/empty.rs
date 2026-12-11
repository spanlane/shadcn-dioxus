use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader,
    EmptyMedia, EmptyMediaVariant, EmptyTitle, Spinner,
};

#[component]
pub fn SpinnerEmpty() -> Element {
    rsx! {
        Empty {
            class: "w-full",
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Icon,
                    Spinner {}
                }
                EmptyTitle { "Processing your request" }
                EmptyDescription {
                    "Please wait while we process your request. Do not refresh the page."
                }
            }
            EmptyContent {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "Cancel"
                }
            }
        }
    }
}
