use dioxus::prelude::*;
use dioxus_icons::lucide::{Pencil, Share, Trash};
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuItemVariant,
    ContextMenuSeparator, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuDestructive() -> Element {
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenuContent {
                ContextMenuGroup {
                    ContextMenuItem {
                        Pencil { class: "size-4", "aria-hidden": "true" }
                        "Edit"
                    }
                    ContextMenuItem {
                        Share { class: "size-4", "aria-hidden": "true" }
                        "Share"
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuItem {
                        variant: ContextMenuItemVariant::Destructive,
                        Trash { class: "size-4", "aria-hidden": "true" }
                        "Delete"
                    }
                }
            }
        }
    }
}
