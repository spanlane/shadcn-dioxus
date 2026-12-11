use dioxus::prelude::*;
use dioxus_icons::lucide::{GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant, Spinner};

#[component]
pub fn MarkerDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker {
                MarkerIcon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Switched to a new branch" }
            }
            Marker { role: "status",
                MarkerIcon { Spinner {} }
                MarkerContent { class: "shimmer", "Thinking..." }
            }
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "Conversation compacted" }
            }
            Marker {
                MarkerIcon { Search { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Explored 4 files" }
            }
        }
    }
}
