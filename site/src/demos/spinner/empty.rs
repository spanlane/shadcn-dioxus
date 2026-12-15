use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Empty, EmptyMediaVariant, Spinner};

#[component]
pub fn SpinnerEmpty() -> Element {
    rsx! {
        Empty::Root {
            class: "w-full",
            Empty::Header {
                Empty::Media {
                    variant: EmptyMediaVariant::Icon,
                    Spinner {}
                }
                Empty::Title { "Processing your request" }
                Empty::Description {
                    "Please wait while we process your request. Do not refresh the page."
                }
            }
            Empty::Content {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "Cancel"
                }
            }
        }
    }
}
