use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription,
    ItemFooter, ItemMedia, ItemMediaVariant, ItemTitle, ItemVariant, Progress, Spinner,
};

#[component]
pub fn SpinnerItem() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4 [--radius:1rem]",
            Item {
                variant: ItemVariant::Outline,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    Spinner {}
                }
                ItemContent {
                    ItemTitle { "Downloading..." }
                    ItemDescription { "129 MB / 1000 MB" }
                }
                ItemActions {
                    class: "hidden sm:flex",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Cancel"
                    }
                }
                ItemFooter {
                    Progress { value: Some(75.0) }
                }
            }
        }
    }
}
