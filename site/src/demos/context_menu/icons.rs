use dioxus::prelude::*;
use dioxus_icons::lucide::{ClipboardPaste, Copy, Scissors, Trash};
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuItemVariant,
    ContextMenuSeparator, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuIcons() -> Element {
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
                        Copy { class: "size-4", "aria-hidden": "true" }
                        "Copy"
                    }
                    ContextMenuItem {
                        Scissors { class: "size-4", "aria-hidden": "true" }
                        "Cut"
                    }
                    ContextMenuItem {
                        ClipboardPaste { class: "size-4", "aria-hidden": "true" }
                        "Paste"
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
