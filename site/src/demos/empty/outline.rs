use dioxus::prelude::*;
use dioxus_icons::lucide::Cloud;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Empty, EmptyMediaVariant};

#[component]
pub fn EmptyOutline() -> Element {
    rsx! {
        Empty::Root {
            class: "border border-dashed",
            Empty::Header {
                Empty::Media {
                    variant: EmptyMediaVariant::Icon,
                    Cloud { "aria-hidden": "true" }
                }
                Empty::Title { "Cloud Storage Empty" }
                Empty::Description {
                    "Upload files to your cloud storage to access them anywhere."
                }
            }
            Empty::Content {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "Upload Files"
                }
            }
        }
    }
}
