use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerVariant};

#[component]
pub fn MarkerShimmer() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker::Root { role: "status",
                Marker::Content { class: "shimmer", "Thinking..." }
            }
            Marker::Root { variant: MarkerVariant::Separator, role: "status",
                Marker::Content { class: "shimmer", "Reading 4 files" }
            }
        }
    }
}
