use dioxus::prelude::*;
use shadcn_dioxus::{ContextMenu, ContextMenuItemVariant};

#[component]
pub fn ContextMenuGroups() -> Element {
    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenu::Content {
                ContextMenu::Group {
                    ContextMenu::Label { "File" }
                    ContextMenu::Item {
                        "New File"
                        ContextMenu::Shortcut { "⌘N" }
                    }
                    ContextMenu::Item {
                        "Open File"
                        ContextMenu::Shortcut { "⌘O" }
                    }
                    ContextMenu::Item {
                        "Save"
                        ContextMenu::Shortcut { "⌘S" }
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::Label { "Edit" }
                    ContextMenu::Item {
                        "Undo"
                        ContextMenu::Shortcut { "⌘Z" }
                    }
                    ContextMenu::Item {
                        "Redo"
                        ContextMenu::Shortcut { "⇧⌘Z" }
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::Item {
                        "Cut"
                        ContextMenu::Shortcut { "⌘X" }
                    }
                    ContextMenu::Item {
                        "Copy"
                        ContextMenu::Shortcut { "⌘C" }
                    }
                    ContextMenu::Item {
                        "Paste"
                        ContextMenu::Shortcut { "⌘V" }
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::Item {
                        variant: ContextMenuItemVariant::Destructive,
                        "Delete"
                        ContextMenu::Shortcut { "⌫" }
                    }
                }
            }
        }
    }
}
