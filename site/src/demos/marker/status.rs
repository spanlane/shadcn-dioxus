use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerVariant, Spinner};

#[component]
pub fn MarkerStatus() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker::Root { role: "status",
                Marker::Icon { Spinner {} }
                Marker::Content { "Compacting conversation" }
            }
            Marker::Root { variant: MarkerVariant::Separator, role: "status",
                Marker::Icon { Spinner {} }
                Marker::Content { "Running tests" }
            }
        }
    }
}
