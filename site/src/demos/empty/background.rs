use dioxus::prelude::*;
use dioxus_icons::lucide::{Bell, RefreshCw};
use shadcn_dioxus::{
    Button, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia,
    EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn EmptyBackground() -> Element {
    rsx! {
        Empty {
            class: "h-full bg-muted/30",
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Icon,
                    Bell { "aria-hidden": "true" }
                }
                EmptyTitle { "No Notifications" }
                EmptyDescription {
                    class: "max-w-xs text-pretty",
                    "You're all caught up. New notifications will appear here."
                }
            }
            EmptyContent {
                Button {
                    variant: ButtonVariant::Outline,
                    RefreshCw { class: "size-4", "aria-hidden": "true" }
                    "Refresh"
                }
            }
        }
    }
}
