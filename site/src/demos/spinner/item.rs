use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemMediaVariant, ItemVariant, Progress, Spinner,
};

#[component]
pub fn SpinnerItem() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4 [--radius:1rem]",
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    Spinner {}
                }
                Item::Content {
                    Item::Title { "Downloading..." }
                    Item::Description { "129 MB / 1000 MB" }
                }
                Item::Actions {
                    class: "hidden sm:flex",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Cancel"
                    }
                }
                Item::Footer {
                    Progress { value: Some(75.0) }
                }
            }
        }
    }
}
