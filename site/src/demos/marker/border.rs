use dioxus::prelude::*;
use dioxus_icons::lucide::{FileText, GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerVariant};

#[component]
pub fn MarkerBorder() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3 py-12",
            Marker::Root { variant: MarkerVariant::Border,
                Marker::Icon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Switched to release-candidate" }
            }
            Marker::Root { variant: MarkerVariant::Border,
                Marker::Icon { Search { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Reviewed 8 related files" }
            }
            Marker::Root { variant: MarkerVariant::Border,
                Marker::Icon { FileText { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Opened implementation notes" }
            }
        }
    }
}
