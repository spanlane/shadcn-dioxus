use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerVariant};

#[component]
pub fn MarkerVariants() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker::Root {
                Marker::Content { "A default marker for inline notes." }
            }
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "A separator marker" }
            }
            Marker::Root { variant: MarkerVariant::Border,
                Marker::Content { "A border marker for row boundaries." }
            }
        }
    }
}
