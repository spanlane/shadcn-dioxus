use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuItemVariant,
    ContextMenuSeparator, ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent,
    ContextMenuSubTrigger, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuSubmenu() -> Element {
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
                        "Copy"
                        ContextMenuShortcut { "⌘C" }
                    }
                    ContextMenuItem {
                        "Cut"
                        ContextMenuShortcut { "⌘X" }
                    }
                }
                ContextMenuSub {
                    ContextMenuSubTrigger { "More Tools" }
                    ContextMenuSubContent {
                        ContextMenuGroup {
                            ContextMenuItem { "Save Page..." }
                            ContextMenuItem { "Create Shortcut..." }
                            ContextMenuItem { "Name Window..." }
                        }
                        ContextMenuSeparator {}
                        ContextMenuGroup {
                            ContextMenuItem { "Developer Tools" }
                        }
                        ContextMenuSeparator {}
                        ContextMenuGroup {
                            ContextMenuItem {
                                variant: ContextMenuItemVariant::Destructive,
                                "Delete"
                            }
                        }
                    }
                }
            }
        }
    }
}
