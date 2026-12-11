use dioxus::prelude::*;
use dioxus_icons::lucide::Cloud;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader,
    EmptyMedia, EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn EmptyOutline() -> Element {
    rsx! {
        Empty {
            class: "border border-dashed",
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Icon,
                    Cloud { "aria-hidden": "true" }
                }
                EmptyTitle { "Cloud Storage Empty" }
                EmptyDescription {
                    "Upload files to your cloud storage to access them anywhere."
                }
            }
            EmptyContent {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "Upload Files"
                }
            }
        }
    }
}
