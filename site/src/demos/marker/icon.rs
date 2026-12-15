use dioxus::prelude::*;
use dioxus_icons::lucide::{BookOpenCheck, GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerVariant};

#[component]
pub fn MarkerWithIcon() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-12 py-12",
            Marker::Root {
                Marker::Icon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Switched to a new branch" }
            }
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Icon { Search { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Explored 4 files" }
            }
            Marker::Root { class: "flex-col",
                Marker::Icon { BookOpenCheck { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Syncing completed" }
            }
        }
    }
}
