use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerContent, MarkerVariant};

#[component]
pub fn MarkerVariants() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker {
                MarkerContent { "A default marker for inline notes." }
            }
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "A separator marker" }
            }
            Marker { variant: MarkerVariant::Border,
                MarkerContent { "A border marker for row boundaries." }
            }
        }
    }
}
