use dioxus::prelude::*;
use shadcn_dioxus::icons::{CircleCheck, Info};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemGroup,
    ItemMedia, ItemMediaVariant, ItemSeparator, ItemSize, ItemTitle, ItemVariant,
};

#[component]
pub fn ItemDemo() -> Element {
    let mut status = use_signal(|| "Select an action to inspect.".to_string());

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-3",
            ItemGroup {
                size: Some(ItemSize::Default),
                Item {
                    variant: ItemVariant::Outline,
                    ItemMedia {
                        variant: ItemMediaVariant::Icon,
                        has_description: true,
                        CircleCheck {}
                    }
                    ItemContent {
                        ItemTitle { "Workspace synced" }
                        ItemDescription { "All 38 registry components are up to date." }
                    }
                    ItemActions {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_press: move |_| status.set("Opened sync report.".to_string()),
                            "View"
                        }
                    }
                }
                ItemSeparator {}
                Item {
                    variant: ItemVariant::Muted,
                    size: ItemSize::Sm,
                    ItemMedia {
                        variant: ItemMediaVariant::Icon,
                        has_description: true,
                        Info {}
                    }
                    ItemContent {
                        ItemTitle { "Two-factor authentication" }
                        ItemDescription { "Add an authenticator app for extra account security." }
                    }
                    ItemActions {
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            on_press: move |_| status.set("Started 2FA setup.".to_string()),
                            "Enable"
                        }
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "{status}"
            }
        }
    }
}
