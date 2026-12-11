use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuItemVariant,
    ContextMenuLabel, ContextMenuSeparator, ContextMenuShortcut, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuGroups() -> Element {
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenuContent {
                ContextMenuGroup {
                    ContextMenuLabel { "File" }
                    ContextMenuItem {
                        "New File"
                        ContextMenuShortcut { "⌘N" }
                    }
                    ContextMenuItem {
                        "Open File"
                        ContextMenuShortcut { "⌘O" }
                    }
                    ContextMenuItem {
                        "Save"
                        ContextMenuShortcut { "⌘S" }
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuLabel { "Edit" }
                    ContextMenuItem {
                        "Undo"
                        ContextMenuShortcut { "⌘Z" }
                    }
                    ContextMenuItem {
                        "Redo"
                        ContextMenuShortcut { "⇧⌘Z" }
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuItem {
                        "Cut"
                        ContextMenuShortcut { "⌘X" }
                    }
                    ContextMenuItem {
                        "Copy"
                        ContextMenuShortcut { "⌘C" }
                    }
                    ContextMenuItem {
                        "Paste"
                        ContextMenuShortcut { "⌘V" }
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuItem {
                        variant: ContextMenuItemVariant::Destructive,
                        "Delete"
                        ContextMenuShortcut { "⌫" }
                    }
                }
            }
        }
    }
}
