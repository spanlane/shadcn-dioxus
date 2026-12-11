use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerContent, MarkerVariant};

#[component]
pub fn MarkerShimmer() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker { role: "status",
                MarkerContent { class: "shimmer", "Thinking..." }
            }
            Marker { variant: MarkerVariant::Separator, role: "status",
                MarkerContent { class: "shimmer", "Reading 4 files" }
            }
        }
    }
}
