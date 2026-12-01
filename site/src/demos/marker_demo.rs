use dioxus::prelude::*;
use shadcn_dioxus::icons::{CircleCheck, Info};
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant};

#[component]
pub fn MarkerDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            Marker {
                variant: MarkerVariant::Default,
                MarkerIcon { Info {} }
                MarkerContent { "Today" }
            }
            Marker {
                variant: MarkerVariant::Separator,
                MarkerIcon { CircleCheck {} }
                MarkerContent { "Build succeeded" }
            }
            Marker {
                variant: MarkerVariant::Border,
                MarkerContent { "Unread messages" }
            }
        }
    }
}
