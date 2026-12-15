use dioxus::prelude::*;
use dioxus_icons::lucide::{Pencil, Share, Trash};
use shadcn_dioxus::{ContextMenu, ContextMenuItemVariant};

#[component]
pub fn ContextMenuDestructive() -> Element {
    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenu::Content {
                ContextMenu::Group {
                    ContextMenu::Item {
                        Pencil { class: "size-4", "aria-hidden": "true" }
                        "Edit"
                    }
                    ContextMenu::Item {
                        Share { class: "size-4", "aria-hidden": "true" }
                        "Share"
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::Item {
                        variant: ContextMenuItemVariant::Destructive,
                        Trash { class: "size-4", "aria-hidden": "true" }
                        "Delete"
                    }
                }
            }
        }
    }
}
