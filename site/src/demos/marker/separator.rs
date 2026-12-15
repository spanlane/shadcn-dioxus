use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerVariant};

#[component]
pub fn MarkerSeparator() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "Today" }
            }
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "Worked for 42s" }
            }
            Marker::Root { variant: MarkerVariant::Separator,
                Marker::Content { "Conversation compacted" }
            }
        }
    }
}
