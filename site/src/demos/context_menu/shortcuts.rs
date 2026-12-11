use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuSeparator,
    ContextMenuShortcut, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuShortcuts() -> Element {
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
                        "Back"
                        ContextMenuShortcut { "⌘[" }
                    }
                    ContextMenuItem {
                        disabled: true,
                        "Forward"
                        ContextMenuShortcut { "⌘]" }
                    }
                    ContextMenuItem {
                        "Reload"
                        ContextMenuShortcut { "⌘R" }
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuItem {
                        "Save"
                        ContextMenuShortcut { "⌘S" }
                    }
                    ContextMenuItem {
                        "Save As..."
                        ContextMenuShortcut { "⇧⌘S" }
                    }
                }
            }
        }
    }
}
