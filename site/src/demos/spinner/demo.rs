use dioxus::prelude::*;
use shadcn_dioxus::{Item, ItemContent, ItemMedia, ItemTitle, ItemVariant, Spinner};

#[component]
pub fn SpinnerDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-xs flex-col gap-4 [--radius:1rem]",
            Item {
                variant: ItemVariant::Muted,
                ItemMedia {
                    Spinner {}
                }
                ItemContent {
                    ItemTitle {
                        class: "line-clamp-1",
                        "Processing payment..."
                    }
                }
                ItemContent {
                    class: "flex-none justify-end",
                    span {
                        class: "text-sm tabular-nums",
                        "$100.00"
                    }
                }
            }
        }
    }
}
