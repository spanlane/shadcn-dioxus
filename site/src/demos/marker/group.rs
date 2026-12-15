use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, FileText, GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerVariant, Spinner};

#[component]
pub fn MarkerGroup() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 py-12",
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "Today" }
            }
            div { class: "flex flex-col gap-2.5",
                Marker::Root { variant: MarkerVariant::Border,
                    Marker::Icon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                    Marker::Content { "Checked out feature/search-index" }
                }
                Marker::Root { variant: MarkerVariant::Border,
                    Marker::Icon { Search { class: "size-4", "aria-hidden": "true" } }
                    Marker::Content { "Scanned 12 source modules" }
                }
                Marker::Root { variant: MarkerVariant::Border,
                    Marker::Icon { FileText { class: "size-4", "aria-hidden": "true" } }
                    Marker::Content { "Updated query parser" }
                }
                Marker::Root {
                    Marker::Icon { Check { class: "size-4", "aria-hidden": "true" } }
                    Marker::Content { "Unit tests passed" }
                }
            }
            Marker::Root { role: "status",
                Marker::Icon { Spinner {} }
                Marker::Content { class: "shimmer", "Building release bundle..." }
            }
        }
    }
}
