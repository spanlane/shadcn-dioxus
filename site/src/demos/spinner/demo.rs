use dioxus::prelude::*;
use shadcn_dioxus::{Item, ItemVariant, Spinner};

#[component]
pub fn SpinnerDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-xs flex-col gap-4 [--radius:1rem]",
            Item::Root {
                variant: ItemVariant::Muted,
                Item::Media {
                    Spinner {}
                }
                Item::Content {
                    Item::Title {
                        class: "line-clamp-1",
                        "Processing payment..."
                    }
                }
                Item::Content {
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
