use dioxus::prelude::*;
use dioxus_icons::lucide::{Bell, RefreshCw};
use shadcn_dioxus::{Button, ButtonVariant, Empty, EmptyMediaVariant};

#[component]
pub fn EmptyBackground() -> Element {
    rsx! {
        Empty::Root {
            class: "h-full bg-muted/30",
            Empty::Header {
                Empty::Media {
                    variant: EmptyMediaVariant::Icon,
                    Bell { "aria-hidden": "true" }
                }
                Empty::Title { "No Notifications" }
                Empty::Description {
                    class: "max-w-xs text-pretty",
                    "You're all caught up. New notifications will appear here."
                }
            }
            Empty::Content {
                Button {
                    variant: ButtonVariant::Outline,
                    RefreshCw { class: "size-4", "aria-hidden": "true" }
                    "Refresh"
                }
            }
        }
    }
}
