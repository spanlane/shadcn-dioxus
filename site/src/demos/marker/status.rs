use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant, Spinner};

#[component]
pub fn MarkerStatus() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker { role: "status",
                MarkerIcon { Spinner {} }
                MarkerContent { "Compacting conversation" }
            }
            Marker { variant: MarkerVariant::Separator, role: "status",
                MarkerIcon { Spinner {} }
                MarkerContent { "Running tests" }
            }
        }
    }
}
