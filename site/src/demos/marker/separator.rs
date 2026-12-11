use dioxus::prelude::*;
use shadcn_dioxus::{Marker, MarkerContent, MarkerVariant};

#[component]
pub fn MarkerSeparator() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "Today" }
            }
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "Worked for 42s" }
            }
            Marker { variant: MarkerVariant::Separator,
                MarkerContent { "Conversation compacted" }
            }
        }
    }
}
