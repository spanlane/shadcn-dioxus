use dioxus::prelude::*;
use dioxus_icons::lucide::{GitBranch, Search};
use shadcn_dioxus::{Marker, MarkerVariant, Spinner};

#[component]
pub fn MarkerDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker::Root {
                Marker::Icon { GitBranch { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Switched to a new branch" }
            }
            Marker::Root { role: "status",
                Marker::Icon { Spinner {} }
                Marker::Content { class: "shimmer", "Thinking..." }
            }
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "Conversation compacted" }
            }
            Marker::Root {
                Marker::Icon { Search { class: "size-4", "aria-hidden": "true" } }
                Marker::Content { "Explored 4 files" }
            }
        }
    }
}
