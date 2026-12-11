use dioxus::prelude::*;
use dioxus_icons::lucide::{BookOpenCheck, GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant};

#[component]
pub fn MarkerWithIcon() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-12 py-12",
            Marker {
                MarkerIcon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Switched to a new branch" }
            }
            Marker { variant: MarkerVariant::Separator,
                MarkerIcon { Search { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Explored 4 files" }
            }
            Marker { class: "flex-col",
                MarkerIcon { BookOpenCheck { class: "size-4", "aria-hidden": "true" } }
                MarkerContent { "Syncing completed" }
            }
        }
    }
}
