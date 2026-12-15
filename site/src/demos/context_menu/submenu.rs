use dioxus::prelude::*;
use shadcn_dioxus::{ContextMenu, ContextMenuItemVariant};

#[component]
pub fn ContextMenuSubmenu() -> Element {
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
                        "Copy"
                        ContextMenu::Shortcut { "⌘C" }
                    }
                    ContextMenu::Item {
                        "Cut"
                        ContextMenu::Shortcut { "⌘X" }
                    }
                }
                ContextMenu::Sub {
                    ContextMenu::SubTrigger { "More Tools" }
                    ContextMenu::SubContent {
                        ContextMenu::Group {
                            ContextMenu::Item { "Save Page..." }
                            ContextMenu::Item { "Create Shortcut..." }
                            ContextMenu::Item { "Name Window..." }
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Group {
                            ContextMenu::Item { "Developer Tools" }
                        }
                        ContextMenu::Separator {}
                        ContextMenu::Group {
                            ContextMenu::Item {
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
