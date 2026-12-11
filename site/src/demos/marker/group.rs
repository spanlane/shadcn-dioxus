use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, FileText, GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerContent, MarkerIcon, MarkerVariant, Spinner};

#[component]
pub fn MarkerGroup() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 py-12",
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "Today" }
            }
            div { class: "flex flex-col gap-2.5",
                Marker { variant: MarkerVariant::Border,
                    MarkerIcon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                    MarkerContent { "Checked out feature/search-index" }
                }
                Marker { variant: MarkerVariant::Border,
                    MarkerIcon { Search { class: "size-4", "aria-hidden": "true" } }
                    MarkerContent { "Scanned 12 source modules" }
                }
                Marker { variant: MarkerVariant::Border,
                    MarkerIcon { FileText { class: "size-4", "aria-hidden": "true" } }
                    MarkerContent { "Updated query parser" }
                }
                Marker {
                    MarkerIcon { Check { class: "size-4", "aria-hidden": "true" } }
                    MarkerContent { "Unit tests passed" }
                }
            }
            Marker { role: "status",
                MarkerIcon { Spinner {} }
                MarkerContent { class: "shimmer", "Building release bundle..." }
            }
        }
    }
}
