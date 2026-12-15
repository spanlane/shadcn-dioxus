use dioxus::prelude::*;
use dioxus_icons::lucide::{ClipboardPaste, Copy, Scissors, Trash};
use shadcn_dioxus::{ContextMenu, ContextMenuItemVariant};

#[component]
pub fn ContextMenuIcons() -> Element {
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
                        Copy { class: "size-4", "aria-hidden": "true" }
                        "Copy"
                    }
                    ContextMenu::Item {
                        Scissors { class: "size-4", "aria-hidden": "true" }
                        "Cut"
                    }
                    ContextMenu::Item {
                        ClipboardPaste { class: "size-4", "aria-hidden": "true" }
                        "Paste"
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
