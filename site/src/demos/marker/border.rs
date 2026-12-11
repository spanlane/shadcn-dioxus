use dioxus::prelude::*;
use dioxus_icons::lucide::{FileText, GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant};

#[component]
pub fn MarkerBorder() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3 py-12",
            Marker { variant: MarkerVariant::Border,
                MarkerIcon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Switched to release-candidate" }
            }
            Marker { variant: MarkerVariant::Border,
                MarkerIcon { Search { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Reviewed 8 related files" }
            }
            Marker { variant: MarkerVariant::Border,
                MarkerIcon { FileText { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Opened implementation notes" }
            }
        }
    }
}
